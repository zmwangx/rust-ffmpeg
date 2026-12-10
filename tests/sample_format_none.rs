#![forbid(unsafe_code)]

use ffmpeg_next::format::Sample;
use ffmpeg_next::frame::Audio;

#[test]
fn sample_none_has_a_name() {
    let frame = Audio::empty();

    assert_eq!(frame.format(), Sample::None);
    assert_eq!(frame.format().name(), "none");
}
