use rich_rs::{
    ColorSystem, ConsoleOptions, PureCapture, PureConsoleOptions, RenderLimits, Segment, Segments,
};

#[test]
fn public_pure_capture_api_is_deterministic() {
    let options = PureConsoleOptions::new(
        ConsoleOptions {
            size: (40, 10),
            max_width: 40,
            max_height: 10,
            is_terminal: false,
            color_system: Some(ColorSystem::Standard),
            disable_line_wrap: false,
            ..ConsoleOptions::default()
        },
        false,
        false,
        false,
        RenderLimits {
            max_work_units: 4,
            max_intermediate_bytes: u64::MAX,
            max_allocated_bytes: u64::MAX,
            max_output_bytes: 3,
        },
    )
    .unwrap();
    let mut capture = PureCapture::new(options);
    capture
        .print_segments(&Segments::from(Segment::new("abc")))
        .unwrap();
    let output = capture.finish();

    assert_eq!(output.bytes, b"abc");
    assert_eq!(output.usage.work_units, 4);
    assert_eq!(output.usage.output_bytes, 3);
}
