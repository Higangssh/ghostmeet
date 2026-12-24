//! Why a source is not recorded, in the words the window shows.

use meetbutler_app::messages::{cannot_record, not_recorded};
use meetbutler_audio::{CaptureError, Source};

#[test]
fn a_missing_microphone_says_what_to_do() {
    assert_eq!(
        cannot_record(&[(Source::Mic, CaptureError::NoDevice)]),
        "마이크를 찾을 수 없습니다. 연결한 뒤 다시 시작하세요."
    );
}

#[test]
fn a_refused_permission_names_the_one_to_allow() {
    let refused = || CaptureError::PermissionDenied("microphone (x)".into());
    let mic = not_recorded(Source::Mic, &refused());
    assert!(mic.contains("마이크 권한"), "{mic}");
    // on macOS system audio comes with the screen recording permission
    let system = not_recorded(Source::System, &refused());
    assert!(system.contains("화면 기록 권한"), "{system}");
}

#[test]
fn an_error_of_the_system_keeps_its_own_words() {
    let text = not_recorded(Source::Mic, &CaptureError::Backend("code -50".into()));
    assert_eq!(text, "마이크를 열지 못했습니다. (code -50)");
}

#[test]
fn every_source_that_failed_is_explained() {
    let text = cannot_record(&[
        (Source::Mic, CaptureError::NoDevice),
        (Source::System, CaptureError::Unsupported("system audio")),
    ]);
    assert!(text.contains("마이크를 찾을 수 없습니다."), "{text}");
    assert!(text.contains("시스템 소리를 녹음할 수 없습니다."), "{text}");
}

#[test]
fn asking_for_no_source_says_to_pick_one() {
    assert_eq!(cannot_record(&[]), "녹음할 소리를 하나 이상 고르세요.");
}
