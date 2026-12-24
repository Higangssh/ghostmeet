//! Why a source is not recorded, in the window's language and with what to do about it.

use meetbutler_audio::{CaptureError, Source};

pub fn not_recorded(source: Source, err: &CaptureError) -> String {
    match (source, err) {
        (Source::Mic, CaptureError::NoDevice) => {
            "마이크를 찾을 수 없습니다. 연결한 뒤 다시 시작하세요.".into()
        }
        (Source::Mic, CaptureError::PermissionDenied(_)) => {
            "마이크 권한이 없습니다. 시스템 설정의 개인정보 보호에서 허용하세요.".into()
        }
        (Source::System, CaptureError::NoDevice) => "소리 출력 장치를 찾을 수 없습니다.".into(),
        (Source::System, CaptureError::PermissionDenied(_)) => {
            "화면 기록 권한이 없어 시스템 소리를 녹음할 수 없습니다. \
             시스템 설정의 개인정보 보호에서 허용하세요."
                .into()
        }
        (_, CaptureError::Unsupported(_)) => {
            format!("이 컴퓨터에서는 {} 녹음할 수 없습니다.", object(source))
        }
        (_, CaptureError::Backend(text)) => {
            format!("{} 열지 못했습니다. ({text})", object(source))
        }
    }
}

/// Nothing opened, so nothing is recorded: every reason.
pub fn cannot_record(failed: &[(Source, CaptureError)]) -> String {
    if failed.is_empty() {
        return "녹음할 소리를 하나 이상 고르세요.".into();
    }
    let reasons: Vec<String> = failed.iter().map(|(s, e)| not_recorded(*s, e)).collect();
    reasons.join(" ")
}

fn object(source: Source) -> &'static str {
    match source {
        Source::Mic => "마이크를",
        Source::System => "시스템 소리를",
    }
}
