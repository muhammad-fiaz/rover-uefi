//! # `VirtIO` Device Protocol and Virtual Hardware
//!
//! Provides the `VirtIO` device protocol abstraction and standard subsystem IDs
//! defined in the OASIS `VirtIO` Specification, plus `VirtIO` GPU
//! 2D and 3D acceleration command structures.

use crate::base::{EfiGuid, EfiStatus};
use core::ffi::c_void;

/// `VirtIO` Device Protocol GUID.
pub const VIRTIO_DEVICE_PROTOCOL_GUID: EfiGuid = EfiGuid::new(
    0xFA92_0010,
    0x6785,
    0x4941,
    [0xB6, 0xEC, 0x49, 0x8C, 0x57, 0x9F, 0x16, 0x0A],
);

/// `VirtIO` Specification Revision Macro: `Major[31:24].Minor[23:16].Revision[15:0]`.
#[inline]
#[must_use]
pub const fn virtio_spec_revision(major: u8, minor: u8, revision: u16) -> u32 {
    ((major as u32) << 24) | ((minor as u32) << 16) | (revision as u32)
}

/// `VirtIO` Subsystem Device IDs.
pub mod device_id {
    /// Network device.
    pub const NETWORK: u16 = 1;
    /// Block device.
    pub const BLOCK: u16 = 2;
    /// Console device.
    pub const CONSOLE: u16 = 3;
    /// Entropy (RNG) device.
    pub const ENTROPY: u16 = 4;
    /// Memory balloon device.
    pub const BALLOON: u16 = 5;
    /// SCSI host bus adapter.
    pub const SCSI: u16 = 8;
    /// 9P transport.
    pub const NINE_P: u16 = 9;
    /// GPU device.
    pub const GPU: u16 = 16;
    /// Input device.
    pub const INPUT: u16 = 18;
    /// Socket device (vsock).
    pub const SOCKET: u16 = 19;
    /// Crypto device.
    pub const CRYPTO: u16 = 20;
    /// `VirtIO` file system (virtio-fs).
    pub const FS: u16 = 26;
}

pub use device_id as virtio_device_id;
pub use status as virtio_status;

/// `VirtIO` Device Status Bits.
pub mod status {
    /// Guest OS has noticed the device.
    pub const ACKNOWLEDGE: u8 = 1;
    /// Guest OS knows how to drive the device.
    pub const DRIVER: u8 = 2;
    /// Driver is set up and ready to drive the device.
    pub const DRIVER_OK: u8 = 4;
    /// Feature negotiation complete.
    pub const FEATURES_OK: u8 = 8;
    /// Device has experienced an error from which it cannot recover.
    pub const DEVICE_NEEDS_RESET: u8 = 64;
    /// Driver gave up on device.
    pub const FAILED: u8 = 128;
}

/// `VirtIO` Map Operation for Shared Memory Access.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VirtioMapOperation {
    /// Read operation from system memory by bus master.
    BusMasterRead = 0,
    /// Write operation to system memory by bus master.
    BusMasterWrite = 1,
    /// Common buffer accessible by both host and bus master.
    BusMasterCommonBuffer = 2,
}

// Function pointer types for the full EfiVirtioDeviceProtocol:

/// Gets device features.
pub type VirtioGetDeviceFeatures =
    unsafe extern "efiapi" fn(this: *mut EfiVirtioDeviceProtocol, features: *mut u64) -> EfiStatus;

/// Sets guest features.
pub type VirtioSetGuestFeatures =
    unsafe extern "efiapi" fn(this: *mut EfiVirtioDeviceProtocol, features: u64) -> EfiStatus;

/// Sets queue address.
pub type VirtioSetQueueAddress =
    unsafe extern "efiapi" fn(this: *mut EfiVirtioDeviceProtocol, ring: *const c_void) -> EfiStatus;

/// Sets queue selection.
pub type VirtioSetQueueSel =
    unsafe extern "efiapi" fn(this: *mut EfiVirtioDeviceProtocol, sel: u16) -> EfiStatus;

/// Sets queue notification.
pub type VirtioSetQueueNotify =
    unsafe extern "efiapi" fn(this: *mut EfiVirtioDeviceProtocol, sel: u16) -> EfiStatus;

/// Sets queue alignment.
pub type VirtioSetQueueAlign =
    unsafe extern "efiapi" fn(this: *mut EfiVirtioDeviceProtocol, align: u32) -> EfiStatus;

/// Sets page size.
pub type VirtioSetPageSize =
    unsafe extern "efiapi" fn(this: *mut EfiVirtioDeviceProtocol, page_size: u32) -> EfiStatus;

/// Gets maximum queue size.
pub type VirtioGetQueueNumMax = unsafe extern "efiapi" fn(
    this: *mut EfiVirtioDeviceProtocol,
    queue_num_max: *mut u16,
) -> EfiStatus;

/// Sets queue size.
pub type VirtioSetQueueNum =
    unsafe extern "efiapi" fn(this: *mut EfiVirtioDeviceProtocol, queue_num: u16) -> EfiStatus;

/// Gets device status.
pub type VirtioGetDeviceStatus = unsafe extern "efiapi" fn(
    this: *mut EfiVirtioDeviceProtocol,
    device_status: *mut u8,
) -> EfiStatus;

/// Sets device status.
pub type VirtioSetDeviceStatus =
    unsafe extern "efiapi" fn(this: *mut EfiVirtioDeviceProtocol, device_status: u8) -> EfiStatus;

/// Writes device-specific header register.
pub type VirtioDeviceWrite = unsafe extern "efiapi" fn(
    this: *mut EfiVirtioDeviceProtocol,
    field_offset: usize,
    field_size: usize,
    buffer_size: usize,
    buffer: *const c_void,
) -> EfiStatus;

/// Reads device-specific header register.
pub type VirtioDeviceRead = unsafe extern "efiapi" fn(
    this: *mut EfiVirtioDeviceProtocol,
    field_offset: usize,
    field_size: usize,
    buffer_size: usize,
    buffer: *mut c_void,
) -> EfiStatus;

/// Allocates shared pages.
pub type VirtioAllocateSharedPages = unsafe extern "efiapi" fn(
    this: *mut EfiVirtioDeviceProtocol,
    num_pages: usize,
    host_address: *mut *mut c_void,
) -> EfiStatus;

/// Frees shared pages.
pub type VirtioFreeSharedPages = unsafe extern "efiapi" fn(
    this: *mut EfiVirtioDeviceProtocol,
    num_pages: usize,
    host_address: *mut c_void,
) -> EfiStatus;

/// Maps shared buffer for device DMA.
pub type VirtioMapShared = unsafe extern "efiapi" fn(
    this: *mut EfiVirtioDeviceProtocol,
    operation: VirtioMapOperation,
    host_address: *mut c_void,
    number_of_bytes: *mut usize,
    device_address: *mut u64,
    mapping: *mut *mut c_void,
) -> EfiStatus;

/// Unmaps shared buffer.
pub type VirtioUnmapShared = unsafe extern "efiapi" fn(
    this: *mut EfiVirtioDeviceProtocol,
    mapping: *mut c_void,
) -> EfiStatus;

/// The complete `VirtIO` Device Protocol.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EfiVirtioDeviceProtocol {
    /// Specification revision encoded with `virtio_spec_revision`.
    pub revision: u32,
    /// Subsystem device ID.
    pub subsystem_device_id: i32,
    /// Gets 64-bit device features.
    pub get_device_features: VirtioGetDeviceFeatures,
    /// Sets 64-bit guest features.
    pub set_guest_features: VirtioSetGuestFeatures,
    /// Sets ring queue address.
    pub set_queue_address: VirtioSetQueueAddress,
    /// Sets queue selector.
    pub set_queue_sel: VirtioSetQueueSel,
    /// Notifies device of queue updates.
    pub set_queue_notify: VirtioSetQueueNotify,
    /// Sets queue alignment.
    pub set_queue_align: VirtioSetQueueAlign,
    /// Sets page size.
    pub set_page_size: VirtioSetPageSize,
    /// Gets maximum queue size.
    pub get_queue_num_max: VirtioGetQueueNumMax,
    /// Sets queue size.
    pub set_queue_num: VirtioSetQueueNum,
    /// Gets device status byte.
    pub get_device_status: VirtioGetDeviceStatus,
    /// Sets device status byte.
    pub set_device_status: VirtioSetDeviceStatus,
    /// Writes device-specific registers.
    pub write_device: VirtioDeviceWrite,
    /// Reads device-specific registers.
    pub read_device: VirtioDeviceRead,
    /// Allocates shared pages.
    pub allocate_shared_pages: VirtioAllocateSharedPages,
    /// Frees shared pages.
    pub free_shared_pages: VirtioFreeSharedPages,
    /// Maps buffer for device DMA.
    pub map_shared_buffer: VirtioMapShared,
    /// Unmaps device DMA buffer.
    pub unmap_shared_buffer: VirtioUnmapShared,
}

// -----------------------------------------------------------------------------
// VirtIO GPU Subsystem Definitions
// -----------------------------------------------------------------------------

/// `VirtIO` GPU Control Queue Index.
pub const VIRTIO_GPU_CONTROL_QUEUE: u16 = 0;

/// `VirtIO` GPU Flag Fence.
pub const VIRTIO_GPU_FLAG_FENCE: u32 = 1;

/// `VirtIO` GPU Control Types (Commands & Responses).
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VirtioGpuCtrlType {
    /// Get display scanout info command.
    CmdGetDisplayInfo = 0x0100,
    /// Create 2D resource command.
    CmdResourceCreate2d = 0x0101,
    /// Unreference 2D resource command.
    CmdResourceUnref = 0x0102,
    /// Set scanout resource command.
    CmdSetScanout = 0x0103,
    /// Flush resource to display command.
    CmdResourceFlush = 0x0104,
    /// Transfer guest RAM buffer to host 2D resource command.
    CmdTransferToHost2d = 0x0105,
    /// Attach backing guest memory to host resource.
    CmdResourceAttachBacking = 0x0106,
    /// Detach backing guest memory from host resource.
    CmdResourceDetachBacking = 0x0107,

    /// Response OK without extra payload.
    RespOkNodata = 0x1100,
    /// Response OK with display info payload.
    RespOkDisplayInfo = 0x1101,
}

/// `VirtIO` GPU Control Header.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuControlHeader {
    /// Command type (`VirtioGpuCtrlType` or response).
    pub ctrl_type: u32,
    /// Flags (e.g. `VIRTIO_GPU_FLAG_FENCE`).
    pub flags: u32,
    /// Fence ID.
    pub fence_id: u64,
    /// Context ID (unused in 2D).
    pub ctx_id: u32,
    /// Padding.
    pub padding: u32,
}

/// `VirtIO` GPU Rectangle.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuRectangle {
    /// X coordinate.
    pub x: u32,
    /// Y coordinate.
    pub y: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// `VirtIO` GPU Pixel Formats.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VirtioGpuFormat {
    /// 32-bit depth, BGRX component order (`DRM_FORMAT_XRGB8888`).
    B8G8R8X8Unorm = 2,
}

/// `VirtIO` GPU Resource Create 2D Command.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuResourceCreate2d {
    /// Control header.
    pub header: VirtioGpuControlHeader,
    /// Non-zero resource ID.
    pub resource_id: u32,
    /// Pixel format (from `VirtioGpuFormat`).
    pub format: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// `VirtIO` GPU Resource Unref Command.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuResourceUnref {
    /// Control header.
    pub header: VirtioGpuControlHeader,
    /// Resource ID.
    pub resource_id: u32,
    /// Reserved padding.
    pub padding: u32,
}

/// `VirtIO` GPU Memory Entry for Scatter-Gather lists.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuMemEntry {
    /// Guest physical address.
    pub addr: u64,
    /// Length of contiguous buffer in bytes.
    pub length: u32,
    /// Reserved padding.
    pub padding: u32,
}

/// `VirtIO` GPU Resource Attach Backing Command.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuResourceAttachBacking {
    /// Control header.
    pub header: VirtioGpuControlHeader,
    /// Resource ID.
    pub resource_id: u32,
    /// Number of memory entries (typically 1 for contiguous EFI framebuffer).
    pub nr_entries: u32,
    /// First memory entry.
    pub entry: VirtioGpuMemEntry,
}

/// `VirtIO` GPU Resource Detach Backing Command.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuResourceDetachBacking {
    /// Control header.
    pub header: VirtioGpuControlHeader,
    /// Resource ID.
    pub resource_id: u32,
    /// Reserved padding.
    pub padding: u32,
}

/// `VirtIO` GPU Set Scanout Command.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuSetScanout {
    /// Control header.
    pub header: VirtioGpuControlHeader,
    /// Rectangle viewport.
    pub rectangle: VirtioGpuRectangle,
    /// Scanout display head ID.
    pub scanout_id: u32,
    /// Resource ID bound to scanout.
    pub resource_id: u32,
}

/// `VirtIO` GPU Transfer to Host 2D Command.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuTransferToHost2d {
    /// Control header.
    pub header: VirtioGpuControlHeader,
    /// Destination rectangle.
    pub rectangle: VirtioGpuRectangle,
    /// Byte offset in host resource backing.
    pub offset: u64,
    /// Resource ID.
    pub resource_id: u32,
    /// Reserved padding.
    pub padding: u32,
}

/// `VirtIO` GPU Resource Flush Command.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuResourceFlush {
    /// Control header.
    pub header: VirtioGpuControlHeader,
    /// Rectangle region to refresh.
    pub rectangle: VirtioGpuRectangle,
    /// Resource ID.
    pub resource_id: u32,
    /// Reserved padding.
    pub padding: u32,
}

/// Maximum number of scanouts supported by `VirtIO` GPU display response.
pub const VIRTIO_GPU_MAX_SCANOUTS: usize = 16;

/// Display Mode scanout entry.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioGpuPmode {
    /// Viewport bounds.
    pub rectangle: VirtioGpuRectangle,
    /// Non-zero if enabled.
    pub enabled: u32,
    /// Mode flags.
    pub flags: u32,
}

/// `VirtIO` GPU Display Information Response.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct VirtioGpuRespDisplayInfo {
    /// Response header (type `RespOkDisplayInfo`).
    pub header: VirtioGpuControlHeader,
    /// Per-scanout display configurations.
    pub pmodes: [VirtioGpuPmode; VIRTIO_GPU_MAX_SCANOUTS],
}

// -----------------------------------------------------------------------------
// Virtqueue Ring Structures (Split & Packed Ring)
// -----------------------------------------------------------------------------

/// Flag indicating that this descriptor buffer continues via `next`.
pub const VRING_DESC_F_NEXT: u16 = 1;
/// Flag indicating that this descriptor buffer is write-only for device (read-only for driver).
pub const VRING_DESC_F_WRITE: u16 = 2;
/// Flag indicating that this buffer contains a list of buffer descriptors.
pub const VRING_DESC_F_INDIRECT: u16 = 4;

/// Virtqueue split ring buffer descriptor.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtqDesc {
    /// Guest physical address of buffer.
    pub addr: u64,
    /// Length of buffer in bytes.
    pub len: u32,
    /// Descriptor flags (`VRING_DESC_F_*`).
    pub flags: u16,
    /// Next descriptor in chain when `VRING_DESC_F_NEXT` is set.
    pub next: u16,
}

/// Available ring flag indicating suppress device interrupts.
pub const VRING_AVAIL_F_NO_INTERRUPT: u16 = 1;

/// Split ring available descriptor table header.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtqAvailHeader {
    /// Available ring flags (`VRING_AVAIL_F_*`).
    pub flags: u16,
    /// Index in ring where driver will place the next entry.
    pub idx: u16,
}

/// Element in used ring indicating consumed descriptor.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtqUsedElem {
    /// Index of start of used descriptor chain.
    pub id: u32,
    /// Total bytes written into buffer by device.
    pub len: u32,
}

/// Used ring flag indicating suppress driver notifications.
pub const VRING_USED_F_NO_NOTIFY: u16 = 1;

/// Split ring used descriptor table header.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtqUsedHeader {
    /// Used ring flags (`VRING_USED_F_*`).
    pub flags: u16,
    /// Index in ring where device placed the last completed entry.
    pub idx: u16,
}

/// Compute total required memory in bytes for a split virtqueue with `num` entries and alignment `align`.
#[must_use]
pub const fn vring_size(num: u32, align: u32) -> usize {
    let desc_bytes = 16 * num;
    let avail_bytes = 6 + (2 * num);
    let align_u32 = if align == 0 { 1 } else { align };
    let unaligned = desc_bytes + avail_bytes;
    let padding = (align_u32 - (unaligned % align_u32)) % align_u32;
    let used_bytes = 6 + (8 * num);
    (unaligned + padding + used_bytes) as usize
}

/// Packed virtqueue descriptor flags.
pub mod packed_flags {
    /// Buffer is available to device if matches driver wrap counter.
    pub const AVAIL: u16 = 1 << 7;
    /// Buffer has been consumed by device if matches device wrap counter.
    pub const USED: u16 = 1 << 15;
}

/// Packed virtqueue descriptor format.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtqPackedDesc {
    /// Guest physical buffer address.
    pub addr: u64,
    /// Buffer length in bytes.
    pub len: u32,
    /// Buffer identifier.
    pub id: u16,
    /// Packed descriptor flags.
    pub flags: u16,
}

// -----------------------------------------------------------------------------
// VirtIO Block Device Definitions (virtio-blk)
// -----------------------------------------------------------------------------

/// Block request: read sectors from device into memory.
pub const VIRTIO_BLK_T_IN: u32 = 0;
/// Block request: write sectors from memory to device.
pub const VIRTIO_BLK_T_OUT: u32 = 1;
/// Block request: flush volatile cache.
pub const VIRTIO_BLK_T_FLUSH: u32 = 4;
/// Block request: get device ID / serial string.
pub const VIRTIO_BLK_T_GET_ID: u32 = 8;

/// Block status: operation successful.
pub const VIRTIO_BLK_S_OK: u8 = 0;
/// Block status: I/O transmission error.
pub const VIRTIO_BLK_S_IOERR: u8 = 1;
/// Block status: unsupported request type.
pub const VIRTIO_BLK_S_UNSUPP: u8 = 2;

/// `VirtIO` block device request header prepended to data transfer.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioBlkReqHeader {
    /// Request type (`VIRTIO_BLK_T_*`).
    pub req_type: u32,
    /// Priority / reserved.
    pub reserved: u32,
    /// Starting sector number (512-byte units).
    pub sector: u64,
}

/// Feature: maximum size of any single segment.
pub const VIRTIO_BLK_F_SIZE_MAX: u64 = 1 << 1;
/// Feature: maximum number of segments in a request.
pub const VIRTIO_BLK_F_SEG_MAX: u64 = 1 << 2;
/// Feature: disk-style geometry specified in configuration.
pub const VIRTIO_BLK_F_GEOMETRY: u64 = 1 << 4;
/// Feature: device is read-only.
pub const VIRTIO_BLK_F_RO: u64 = 1 << 5;
/// Feature: block size is specified in configuration.
pub const VIRTIO_BLK_F_BLK_SIZE: u64 = 1 << 6;
/// Feature: device supports flush command.
pub const VIRTIO_BLK_F_FLUSH: u64 = 1 << 9;
/// Feature: device exports topology information.
pub const VIRTIO_BLK_F_TOPOLOGY: u64 = 1 << 10;
/// Feature: device supports writeback cache configuration.
pub const VIRTIO_BLK_F_CONFIG_WCE: u64 = 1 << 11;

/// `VirtIO` block configuration space layout.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioBlkConfig {
    /// Total storage capacity in 512-byte sectors.
    pub capacity: u64,
    /// Maximum segment size in bytes.
    pub size_max: u32,
    /// Maximum number of segments.
    pub seg_max: u32,
    /// Number of cylinders.
    pub cylinders: u16,
    /// Number of heads.
    pub heads: u8,
    /// Number of sectors per track.
    pub sectors: u8,
    /// Block size in bytes (typically 512 or 4096).
    pub blk_size: u32,
    /// Physical block exponent: `2^physical_block_exp * blk_size`.
    pub physical_block_exp: u8,
    /// Alignment offset in logical blocks.
    pub alignment_offset: u8,
    /// Minimum I/O size in blocks.
    pub min_io_size: u16,
    /// Optimal I/O size in blocks.
    pub opt_io_size: u32,
    /// Writeback cache enable byte.
    pub writeback: u8,
}

// -----------------------------------------------------------------------------
// `VirtIO` Network Device Definitions (virtio-net)
// -----------------------------------------------------------------------------

/// Feature: device handles packets with partial checksum.
pub const VIRTIO_NET_F_CSUM: u64 = 1 << 0;
/// Feature: driver handles packets with partial checksum.
pub const VIRTIO_NET_F_GUEST_CSUM: u64 = 1 << 1;
/// Feature: device configuration provides MAC address.
pub const VIRTIO_NET_F_MAC: u64 = 1 << 5;
/// Feature: device supports link status reporting.
pub const VIRTIO_NET_F_STATUS: u64 = 1 << 16;
/// Feature: device specifies maximum transmission unit (`MTU`).
pub const VIRTIO_NET_F_MTU: u64 = 1 << 24;
/// Feature: device specifies link speed and duplex.
pub const VIRTIO_NET_F_SPEED_DUPLEX: u64 = 1 << 63;

/// Link status bit indicating network link is up.
pub const VIRTIO_NET_S_LINK_UP: u16 = 1;
/// Link status bit indicating gratuitous packet announcement needed.
pub const VIRTIO_NET_S_ANNOUNCE: u16 = 2;

/// `VirtIO` network packet header prepended to every ethernet frame.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioNetHdr {
    /// Packet flags.
    pub flags: u8,
    /// Segmentation offload type.
    pub gso_type: u8,
    /// Ethernet header length.
    pub hdr_len: u16,
    /// GSO maximum segment size.
    pub gso_size: u16,
    /// Checksum calculation start offset.
    pub csum_start: u16,
    /// Checksum destination offset.
    pub csum_offset: u16,
    /// Number of merged receive buffers (when `VIRTIO_NET_F_MRG_RXBUF` is negotiated).
    pub num_buffers: u16,
}

/// `VirtIO` network configuration space layout.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioNetConfig {
    /// Hardware MAC address.
    pub mac: [u8; 6],
    /// Link status flags (`VIRTIO_NET_S_*`).
    pub status: u16,
    /// Maximum number of virtqueue pairs.
    pub max_virtqueue_pairs: u16,
    /// Maximum Transmission Unit in bytes.
    pub mtu: u16,
    /// Link speed in Mbps.
    pub speed: u32,
    /// Duplex mode (0 = half, 1 = full).
    pub duplex: u8,
}

// -----------------------------------------------------------------------------
// `VirtIO` Console Device Definitions (virtio-console)
// -----------------------------------------------------------------------------

/// Console control event: port added.
pub const VIRTIO_CONSOLE_DEVICE_READY: u16 = 0;
/// Console control event: port added.
pub const VIRTIO_CONSOLE_PORT_ADD: u16 = 1;
/// Console control event: port opened.
pub const VIRTIO_CONSOLE_PORT_OPEN: u16 = 3;
/// Console control event: window resize.
pub const VIRTIO_CONSOLE_RESIZE: u16 = 4;

/// `VirtIO` console configuration space layout.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioConsoleConfig {
    /// Number of columns in characters.
    pub cols: u16,
    /// Number of rows in characters.
    pub rows: u16,
    /// Maximum number of multiplexed ports.
    pub max_nr_ports: u32,
    /// Emergency write character buffer.
    pub emerg_wr: u32,
}

/// Control message header exchanged on the console control virtqueue.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtioConsoleControl {
    /// Port identifier.
    pub id: u32,
    /// Control event type (`VIRTIO_CONSOLE_*`).
    pub event: u16,
    /// Event-specific value (e.g. 1 for open, 0 for close).
    pub value: u16,
}

// -----------------------------------------------------------------------------
// VirtIO MMIO Transport Definitions (OASIS Specification)
// -----------------------------------------------------------------------------

/// Magic value register offset (reading returns `0x7472_6976` "virt").
pub const VIRTIO_MMIO_MAGIC_VALUE: usize = 0x000;
/// Magic value 4-byte constant.
pub const VIRTIO_MMIO_MAGIC: u32 = 0x7472_6976;
/// Device version register offset (1 for legacy, 2 for modern).
pub const VIRTIO_MMIO_VERSION: usize = 0x004;
/// Subsystem device ID register offset.
pub const VIRTIO_MMIO_DEVICE_ID: usize = 0x008;
/// Subsystem vendor ID register offset (`0x554D_4551` "QEMU").
pub const VIRTIO_MMIO_VENDOR_ID: usize = 0x00C;
/// Device feature bits 0..31 register offset.
pub const VIRTIO_MMIO_DEVICE_FEATURES: usize = 0x010;
/// Device feature word selection register offset.
pub const VIRTIO_MMIO_DEVICE_FEATURES_SEL: usize = 0x014;
/// Driver feature bits 0..31 register offset.
pub const VIRTIO_MMIO_DRIVER_FEATURES: usize = 0x020;
/// Driver feature word selection register offset.
pub const VIRTIO_MMIO_DRIVER_FEATURES_SEL: usize = 0x024;
/// Queue selector register offset.
pub const VIRTIO_MMIO_QUEUE_SEL: usize = 0x030;
/// Maximum queue size register offset.
pub const VIRTIO_MMIO_QUEUE_NUM_MAX: usize = 0x034;
/// Queue size configuration register offset.
pub const VIRTIO_MMIO_QUEUE_NUM: usize = 0x038;
/// Queue ready bit register offset (modern v2).
pub const VIRTIO_MMIO_QUEUE_READY: usize = 0x044;
/// Queue notification trigger register offset.
pub const VIRTIO_MMIO_QUEUE_NOTIFY: usize = 0x050;
/// Interrupt status bitmask register offset.
pub const VIRTIO_MMIO_INTERRUPT_STATUS: usize = 0x060;
/// Interrupt acknowledge register offset.
pub const VIRTIO_MMIO_INTERRUPT_ACK: usize = 0x064;
/// Device status register offset.
pub const VIRTIO_MMIO_STATUS: usize = 0x070;
/// Low 32 bits of descriptor table guest physical address.
pub const VIRTIO_MMIO_QUEUE_DESC_LOW: usize = 0x080;
/// High 32 bits of descriptor table guest physical address.
pub const VIRTIO_MMIO_QUEUE_DESC_HIGH: usize = 0x084;
/// Low 32 bits of driver available ring address.
pub const VIRTIO_MMIO_QUEUE_DRIVER_LOW: usize = 0x090;
/// High 32 bits of driver available ring address.
pub const VIRTIO_MMIO_QUEUE_DRIVER_HIGH: usize = 0x094;
/// Low 32 bits of device used ring address.
pub const VIRTIO_MMIO_QUEUE_DEVICE_LOW: usize = 0x0A0;
/// High 32 bits of device used ring address.
pub const VIRTIO_MMIO_QUEUE_DEVICE_HIGH: usize = 0x0A4;
/// Device-specific configuration space base offset.
pub const VIRTIO_MMIO_CONFIG: usize = 0x100;

/// MMIO transport wrapper for probing and configuring `VirtIO` memory-mapped peripherals.
#[derive(Clone, Copy, Debug)]
pub struct VirtioMmioDevice {
    /// Base physical MMIO address of the peripheral.
    pub base_addr: usize,
}

impl VirtioMmioDevice {
    /// Creates a `VirtioMmioDevice` wrapper at the specified memory-mapped base address.
    #[must_use]
    pub const fn new(base_addr: usize) -> Self {
        Self { base_addr }
    }

    /// Reads a 32-bit register at `offset` bytes from base.
    #[must_use]
    pub fn read_reg32(&self, offset: usize) -> u32 {
        let ptr = (self.base_addr + offset) as *const u32;
        unsafe { core::ptr::read_volatile(ptr) }
    }

    /// Writes a 32-bit value to register at `offset` bytes from base.
    pub fn write_reg32(&self, offset: usize, value: u32) {
        let ptr = (self.base_addr + offset) as *mut u32;
        unsafe { core::ptr::write_volatile(ptr, value) }
    }

    /// Checks whether the MMIO region exhibits the required `VirtIO` magic number (`0x7472_6976`).
    #[must_use]
    pub fn is_valid_magic(&self) -> bool {
        self.read_reg32(VIRTIO_MMIO_MAGIC_VALUE) == VIRTIO_MMIO_MAGIC
    }

    /// Returns the hardware version of the MMIO interface (1 = legacy, 2 = modern).
    #[must_use]
    pub fn version(&self) -> u32 {
        self.read_reg32(VIRTIO_MMIO_VERSION)
    }

    /// Returns the subsystem device ID.
    #[must_use]
    pub fn device_id(&self) -> u32 {
        self.read_reg32(VIRTIO_MMIO_DEVICE_ID)
    }

    /// Reads the current device status byte.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn status(&self) -> u8 {
        self.read_reg32(VIRTIO_MMIO_STATUS) as u8
    }

    /// Sets or appends flags to the device status register.
    pub fn set_status(&self, status: u8) {
        self.write_reg32(VIRTIO_MMIO_STATUS, u32::from(status));
    }

    /// Resets the device by writing 0 to the status register.
    pub fn reset(&self) {
        self.write_reg32(VIRTIO_MMIO_STATUS, 0);
    }
}
