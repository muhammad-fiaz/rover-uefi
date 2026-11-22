//! # USB
//!
//! USB I/O, host controller, and descriptor
//! parsing.

pub mod descriptor;
pub mod device;
#[path = "ehci/mod.rs"]
pub mod ehci;
pub mod endpoint;
pub mod enumeration;
pub mod function_io;
pub mod guid;
#[path = "hid/mod.rs"]
pub mod hid;
pub mod host_controller;
pub mod interface;
#[path = "mass_storage/mod.rs"]
pub mod mass_storage;
pub mod ohci;
pub mod types;
pub mod uhci;
pub mod usb_io;
pub mod validation;
pub mod xhci;

pub use function_io::{
    EfiUsbFnIoProtocol, USBFN_IO_PROTOCOL_GUID, USBFN_IO_PROTOCOL_REVISION, UsbConfigDescriptor,
    UsbConfigInfo, UsbDeviceDescriptor, UsbDeviceInfo, UsbEndpointDescriptor, UsbFnBusSpeed,
    UsbFnDeviceInfoId, UsbFnEndpointDirection, UsbFnEndpointType, UsbFnIo, UsbFnMessage,
    UsbFnMessagePayload, UsbFnPolicyType, UsbFnPortType, UsbFnTransferResult, UsbFnTransferStatus,
    UsbInterfaceDescriptor, UsbInterfaceInfo,
};
pub use guid::{USB_IO_GUID, USB2_HC_GUID};
pub use host_controller::{EfiUsb2HcProtocol, Usb2Hc, Usb3Hc};
pub use ohci::{
    OHCI_CC_NO_ERROR, OHCI_CC_STALLED, OhciController, OhciEd, OhciEdConfig, OhciGtd, OhciHcca,
};
pub use uhci::{
    UHCI_PID_IN, UHCI_PID_OUT, UHCI_PID_SETUP, UhciFrameListPointer, UhciQh, UhciTd, UhciTdConfig,
};
pub use usb_io::protocol::{EfiUsbIoProtocol, UsbIo};
