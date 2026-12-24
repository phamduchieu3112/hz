# Gia Lô 0.1.11 protocol compatibility

Source review on 2026-12-25 compares ctdoteam1110/ctdozlite d957edc through
0c4edca7f81b4897fad6cfa2f5184979daac3763 (annotated v0.2.1) with hz f4c7459.
All examples are synthetic. No live traffic, response status or user data was collected.

| Upstream evidence | Observed contract | Offline verification |
| --- | --- | --- |
| 50cc72d, chat.rs | A direct pin carries conversationId and a nested topic with pinAct 1 and src -1. A group uses grid and pinAct without src or needPin. Unpin uses topics and version for direct threads or boardVersion for groups. Error 183 requests a fresh board version before one retry. | tests/support/board_pin_protocol_tests.rs covers both bodies, unpin and list decoding. |
| 2466ceb, e67d060, chat.rs | Encode style spans using UTF-16 offsets and lengths. Preserve incoming propertyExt and mobile decorations when decoding. Outgoing presets use RTF tokens. | tests/support/text_effect_protocol_tests.rs includes a surrogate pair, edits and received styles. |
| 8d6feaf, 8481583, socket.rs and chat.rs | WebSocket version 1, command 2, subcommand 2 carries eventId in milliseconds and status (0 background, 1 active, 2 entering foreground, 3 leaving). HTTP profile ping uses the session profile endpoint with status and the existing device field. | tests/active_ping_regressions.rs checks the frame. No live HTTP request was made. |
| 5272d77, 9eca4ee, socket.rs | Await authentication with a deadline, retire stalled connections, back off on refused credentials and route through the configured proxy. | tests/ws_stall_regressions.rs, tests/ws_active_slot_regressions.rs and tests/proxy_tunnel_regressions.rs use local transports. |
| 75f2518, endpoints.rs | File and video downloads use additional HTTPS suffixes with strict hostname boundaries. Reject credentials, lookalikes and nonstandard ports. | tests/sync_v2_protocol_regressions.rs covers accepted and rejected URLs and diagnostic redaction. |
| 8e233ce, 60b7cd4 | Self-originated signalling from another device should not ring. An answered call may lack duration. | tests/call_outgoing_other_device_regressions.rs and tests/delete_and_call_card_regressions.rs. |

Session request encoding and signing helpers are unchanged. The dependency update
retains the Sync V2 provider and known-answer vectors in tests/sync_v2_crypto_regressions.rs.
The five-second undo window is local and precedes the existing delete or recall command.