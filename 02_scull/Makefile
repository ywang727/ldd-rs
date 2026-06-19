DRIVER_NAME := scull

ifneq ($(KERNELRELEASE),)

obj-m := $(DRIVER_NAME).o

else


PWD := $(shell pwd)
KDIR ?= /lib/modules/$(shell uname -r)/build
BUILD_DIR := $(PWD)/build

default:
	@echo ">> Preparing build directory..."
	@mkdir -p $(BUILD_DIR)
	@cp *.rs $(BUILD_DIR)/
	@cp Makefile $(BUILD_DIR)/

	@echo ">> Starting kernel module compilation..."
	$(MAKE) LLVM=1 -C $(KDIR) M=$(BUILD_DIR) modules
	@cp $(BUILD_DIR)/$(DRIVER_NAME).ko $(PWD)/
	
	@echo ">> Compilation complete!"

clean:
	@echo ">> Cleaning build files..."
	rm -rf $(BUILD_DIR)
	rm -f *.ko

load:
	@echo ">> Loading kernel module..."
	sudo insmod $(DRIVER_NAME).ko

unload:
	@echo ">> Unloading kernel module..."
	sudo rmmod $(DRIVER_NAME).ko
02_scull/Makefile


.PHONY: ra

endif