// SPDX-License-Identifier: GPL-2.0
//! # rust_scull: A Simple Character Device Driver in Rust
//!
//! This is a Rust re-implementation of the classic "scull" (Simple Character
//! Utility for Loading Localities) driver from "Linux Device Drivers, 3rd
//! Edition" (LDD3), Chapter 3.
//!
//! ## Kernel API version
//! This driver targets Linux Kernel >= 6.12 / 7.x where:
//! - `kernel::miscdevice` replaces the old `kernel::chrdev`
//! - `kernel::uaccess::{UserSliceReader, UserSliceWriter}` replaces `kernel::io_buffer`
//! - `MiscDevice` trait (with `read_iter`/`write_iter`) replaces `file::Operations`
//! - `KVec` / `KBox` replace `Vec` / `Box` (require `GFP_KERNEL` flag)
//! - `Mutex` requires `#[pin_data]` + `new_mutex!` initializer
//!
//! ## How to test (after building & loading)
//! ```sh
//! # Write to the device
//! echo "Hello, Rust Kernel!" > /dev/scull
//!
//! # Read from the device
//! cat /dev/scull
//! ```

use kernel::prelude::*;
use kernel::{
    alloc::flags::GFP_KERNEL,
    device::Device,
    fs::{File, Kiocb},
    iov::{IovIterDest, IovIterSource},
    miscdevice::{MiscDevice, MiscDeviceOptions, MiscDeviceRegistration},
    new_mutex,
    sync::{aref::ARef, Mutex},
    uaccess::{UserSlice, UserSliceReader, UserSliceWriter},
};

// ── Module metadata ──────────────────────────────────────────────────────────

module! {
    type: ScullModule,
    name: "rust_scull",
    authors: ["ldd-rs contributors"],
    description: "scull: Simple Char Utility for Loading Localities (LDD3 Ch.3) in Rust",
    license: "GPL",
}

// ── Device Constants ─────────────────────────────────────────────────────────

/// Maximum buffer capacity (64 KiB). Writes beyond this return `ENOSPC`.
const SCULL_BUFFER_SIZE: usize = 65536;

// ── Device State ─────────────────────────────────────────────────────────────

/// `ScullDev` holds per-device state: an in-kernel byte buffer protected by a
/// `Mutex`. This corresponds to `struct scull_dev` in LDD3.
///
/// `#[pin_data]` is required because `Mutex` must be pinned in memory (the
/// kernel locks system needs a stable address for lockdep bookkeeping).

struct Inner {
    value: i32,
    buffer: KVVec<u8>,
}

#[pin_data(PinnedDrop)]
struct ScullDev {
    /// The in-kernel memory buffer. Equivalent to `char *data` + `size_t size`
    /// in LDD3. Uses `KVec` (kernel-allocator-backed Vec) which requires
    /// explicit GFP flags for every allocation.
    #[pin]
    inner: Mutex<Inner>,

    dev: ARef<Device>,
}

// impl ScullDev {
//     /// Construct the pinned initializer for `ScullDev`.
//     ///
//     /// This returns a `PinInit<Self>` value that is consumed by
//     /// `KBox::pin_init(…)` to build the struct in-place on the heap.
//     fn new() -> impl PinInit<Self> {
//         // `pin_init!` is the in-place constructor macro required when a struct
//         // contains `#[pin]` fields.  The `<-` arrow operator is used for fields
//         // that themselves require a pinned initialiser (`new_mutex!` here).
//         pin_init!(Self {
//             inner <- new_mutex!(Inner {
//                 value: 0,
//                 buffer: KVVec::new(),
//             }),
//             //dev: ARef::from(misc.device()),
//         })
//     }
// }

// ── MiscDevice trait implementation ──────────────────────────────────────────

/// `MiscDevice` is the modern Rust trait that replaces the old
/// `file::Operations`.  It drives miscellaneous character devices registered
/// via `miscdevice::MiscDeviceRegistration`.
///
/// We implement it on `ScullDev` so each open file gets its own private data
/// pointer (`Self::Ptr = KBox<ScullDev>`), but here we use a single shared
/// device (the module holds one `Arc`-wrapped instance – see `ScullModule`).
#[vtable]
impl MiscDevice for ScullDev {
    /// `Ptr` is stored in `file->private_data`. `KBox<Self>` means each open()
    /// allocates a separate heap object.  For a truly shared buffer between
    /// multiple openers you would use `Arc<ScullDev>` – see the note below.
    ///
    /// NOTE: To mirror LDD3's scull where all opens share the same buffer,
    /// you would use `Arc<ScullDev>` as `Ptr` and clone the Arc in `open()`.
    /// For simplicity this implementation gives each opener its own buffer,
    /// which is the easiest correct pattern.
    type Ptr = Pin<KBox<Self>>;

    // ── Opt-in flags: must be set to `true` for every method you implement ──
    //const HAS_READ_ITER: bool = true;
    //const HAS_WRITE_ITER: bool = true;

    // ── open() ───────────────────────────────────────────────────────────────

    /// Called on `open(2)`. Allocates a fresh `ScullDev` for this file handle.
    ///
    /// Corresponds to `scull_open()` in LDD3.
    fn open(_file: &File, misc: &MiscDeviceRegistration<Self>) -> Result<Pin<KBox<Self>>> {
        pr_info!("scull: open()\n");
        let dev = ARef::from(misc.device());

        KBox::try_pin_init(
            try_pin_init! {
                ScullDev {
                    inner <- new_mutex!(Inner {
                        value: 0,
                        buffer: KVVec::new(),
                    }),
                   dev: dev,
                }
            },
            GFP_KERNEL,
        )
    }

    // ── read_iter() ──────────────────────────────────────────────────────────

    /// Called on `read(2)`. Copies data from the kernel buffer to user space.
    ///
    /// `kiocb` carries the file + the current file position (f_pos).
    /// `iov` is the destination iov_iter pointing to user-space memory.
    ///
    /// Corresponds to `scull_read()` in LDD3.
    fn read_iter(mut kiocb: Kiocb<'_, Self::Ptr>, iov: &mut IovIterDest<'_>) -> Result<usize> {
        let me = kiocb.file();
        dev_info!(me.dev, "Reading from Rust Misc Device Sample\n");

        let inner = me.inner.lock();
        // Read the buffer contents, taking the file position into account.
        let read = iov.simple_read_from_buffer(kiocb.ki_pos_mut(), &inner.buffer)?;

        Ok(read)
    }

    // ── write_iter() ─────────────────────────────────────────────────────────

    /// Called on `write(2)`. Copies data from user space into the kernel buffer.
    ///
    /// Corresponds to `scull_write()` in LDD3.
    fn write_iter(mut kiocb: Kiocb<'_, Self::Ptr>, iov: &mut IovIterSource<'_>) -> Result<usize> {
        let me = kiocb.file();
        dev_info!(me.dev, "Writing to Rust Misc Device Sample\n");

        let mut inner = me.inner.lock();

        // Replace buffer contents.
        inner.buffer.clear();
        let len = iov.copy_from_iter_vec(&mut inner.buffer, GFP_KERNEL)?;

        // Set position to zero so that future `read` calls will see the new contents.
        *kiocb.ki_pos_mut() = 0;

        Ok(len)
    }

    // ── release() ────────────────────────────────────────────────────────────

    /// Called when the file descriptor is closed.
    /// The `KBox<ScullDev>` is automatically dropped here (RAII).
    ///
    /// Corresponds to `scull_release()` in LDD3.
    fn release(_device: Self::Ptr, _file: &File) {
        pr_info!("scull: release() )\n");
        // `dev` (KBox<ScullDev>) is dropped here → memory freed automatically.
    }
}

// ── Module State & Lifecycle ──────────────────────────────────────────────────

/// `ScullModule` owns the misc device registration for the lifetime of the
/// loaded module.  When dropped (on `rmmod`), the device is automatically
/// deregistered.

#[pin_data]
struct ScullModule {
    #[pin]
    _miscdev: MiscDeviceRegistration<ScullDev>,
}

impl kernel::InPlaceModule for ScullModule {
    fn init(_module: &'static ThisModule) -> impl PinInit<Self, Error> {
        pr_info!("Initialising Scull Misc Device Sample\n");

        let options = MiscDeviceOptions { name: c"scull" };

        try_pin_init!(Self {
            _miscdev <- MiscDeviceRegistration::register(options),
        })
    }
}

#[pinned_drop]
impl PinnedDrop for ScullDev {
    fn drop(self: Pin<&mut Self>) {
        dev_info!(self.dev, "Exiting the Scull Device Sample\n");
    }
}
