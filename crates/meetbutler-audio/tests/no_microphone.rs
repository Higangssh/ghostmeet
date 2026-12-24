//! What a Mac without a microphone reports: CoreAudio's default input is device 0 there,
//! cpal hands it out as a device, and only reading its format fails, with a bare code.

use meetbutler_audio::mic::format_error;
use meetbutler_audio::CaptureError;

fn bad_object() -> CaptureError {
    CaptureError::Backend("OSStatus: 560947818".into())
}

#[test]
fn a_default_device_that_fails_with_no_input_around_is_no_device() {
    assert!(matches!(
        format_error(bad_object(), 0),
        CaptureError::NoDevice
    ));
}

#[test]
fn a_real_device_that_fails_keeps_its_error() {
    assert!(matches!(
        format_error(bad_object(), 1),
        CaptureError::Backend(_)
    ));
}

#[test]
fn a_refused_permission_is_not_a_missing_device() {
    let refused = CaptureError::PermissionDenied("microphone".into());
    assert!(matches!(
        format_error(refused, 0),
        CaptureError::PermissionDenied(_)
    ));
}
