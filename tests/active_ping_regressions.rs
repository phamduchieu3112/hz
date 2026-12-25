use zalo_rust::socket::*;

#[test]
fn active_ping_frame_matches_zalo_pc_keep_active_wire_format() {
    let frame = encode_active_ping_frame(1_798_034_500_000, ACTIVE_STATUS_FIRST_FOREGROUND);
    let (ver, cmd, sub, body) = decode_frame(&frame).expect("valid active ping frame");
    assert_eq!(ver, 1);
    assert_eq!(cmd, CMD_PING);
    assert_eq!(sub, SUB_KEEP_ACTIVE);
    assert_eq!(body["eventId"], 1_798_034_500_000u64);
    assert_eq!(body["status"], 2);
}
