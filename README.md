# dma_x86

`dma_x86` `#![no_std]` DMA driver for x86/x86_64, used to bare-metal and OS dev or other drivers. It can configure DMA controller and use for transfer data from the periphery bypassing the processor

## example

Example of work DMA with this crate [example/floppy](./example/floppy).

```rust
let floppy_disk = DmaMasterChannel::new(
        &dma_x86_64::PossibleMasterChannels::FloppyDisk
    );
let enternet = DmaSlaveChannel::new(
        &dma_x86_64::PossibleSlaveChannels::Enternet
    );

floppy.mask_channel();
enternet.reset_flip_flop();