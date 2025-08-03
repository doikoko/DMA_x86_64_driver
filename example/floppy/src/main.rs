#![no_std]
#![no_main]
#![allow(dead_code)]

use core::panic::PanicInfo;

use dma_x86_64::{AutoChangeAddr, DMAMode, Dma, DmaMasterChannel, DmaSlaveChannel, IncOrDec, PossibleMasterChannels, Result, TransferType};

fn initialize_floppy_dma(floppy: &DmaMasterChannel) -> Result{
    if let PossibleMasterChannels::FloppyDisk = *floppy.channel{
        floppy.mask_channel();
        floppy.reset_flip_flop();
        floppy.set_start_addr(0x00, 0x1000);
        floppy.reset_flip_flop();
        floppy.set_repeats(0x23FF);
        floppy.unmask_channel();

        Result::Ok
    } else {
        Result::Err
    }
}
fn prepare_for_floppy_dma_write(floppy: &DmaMasterChannel) -> Result{
    if let PossibleMasterChannels::FloppyDisk = *floppy.channel{
        floppy.mask_channel();
        floppy.set_mod(TransferType::PeriphalIsReadFromMemory,
            AutoChangeAddr::True,
            IncOrDec::Inc,
            DMAMode::SingleDMATransfer
        );

        Result::Ok
    } else {
        Result::Err
    }
}
// copy example from https://wiki.osdev.org/ISA_DMA
fn main() {
    let floppy_disk = DmaMasterChannel::new(
        &PossibleMasterChannels::FloppyDisk
    );
    
    let error_msg = "need to use channel floppy disk";
    initialize_floppy_dma(&floppy_disk)
        .expect(error_msg);

    prepare_for_floppy_dma_write(&floppy_disk)
        .expect(error_msg);
}

#[panic_handler]
fn panic(_: &PanicInfo) -> !{
    loop { unsafe { core::arch::asm!("hlt") } }
}