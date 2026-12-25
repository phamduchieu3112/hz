//! `HydrateMatchIndex` must pick exactly the message the old linear scan
//! (`messages.iter().position(rule)`) picked while hydrating stored rows.

use zalo_rust::chat::{ChatMessage, Thread};
use zalo_rust::hydrate_match::{hydrate_ts_close, HydrateMatchIndex};
use zalo_rust::message_model::MessageKind;
use zalo_rust::store::{hydrate_row_matches, hydrate_tombstone_matches, MessageStore};

/// Small deterministic generator (no external crates).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[(self.next() as usize) % items.len()]
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }
}

const IDS: &[&str] = &[
    "",
    "0",
    "7000000001",
    "7000000002",
    "7000000003",
    "1700000000123",
    "out_42",
    "out_43",
    "42",
    "43",
    "backup:9",
    "g1_1700000000000",
];
const CLIS: &[&str] = &["", "", "42", "43", "44", "7000000001", "1700000000123"];
const TEXTS: &[&str] = &[
    "ok",
    " ok ",
    "ok\n",
    "[Hình ảnh]",
    "[Tin nhắn đã thu hồi]",
    "",
    "chào",
    "Tin nhắn đã biến mất",
];

fn random_message(rng: &mut Lcg) -> ChatMessage {
    let ts_base = [
        0_i64,
        1_700_000_000_000,
        1_700_000_003_000,
        1_700_000_009_000,
    ];
    let mut m = ChatMessage {
        id: rng.pick(IDS).into(),
        client_message_id: rng.pick(CLIS).into(),
        text: rng.pick(TEXTS).into(),
        ts: ts_base[(rng.next() as usize) % ts_base.len()] + (rng.next() % 3) as i64,
        is_outgoing: rng.chance(50),
        ..Default::default()
    };
    if rng.chance(10) {
        m.backup_local_id = Some(rng.pick(&["backup:9", "7000000002", "b7"]).into());
    }
    if rng.chance(10) {
        m.backup_media_ref = Some("backup-media:x".into());
    }
    if rng.chance(15) {
        m.kind = MessageKind::Photo;
    }
    if rng.chance(10) {
        m.link_url = Some(rng.pick(&["https://a", "https://b"]).into());
    }
    if rng.chance(5) {
        m.sticker_id = Some(1);
    }
    m
}

/// Mutate a matched message the way hydration merges can (id, client id, text, backup id).
fn merge_like_hydration(rng: &mut Lcg, existing: &mut ChatMessage, cm: &ChatMessage) {
    if rng.chance(40) && existing.client_message_id.is_empty() {
        existing.client_message_id = cm.client_message_id.clone();
    }
    if rng.chance(40) {
        existing.id = cm.id.clone();
    }
    if rng.chance(40) {
        existing.text = cm.text.clone();
    }
    if rng.chance(15) {
        existing.backup_local_id = cm.backup_local_id.clone();
    }
}

fn run_rounds(rule: fn(&ChatMessage, &ChatMessage) -> bool, seed: u64) -> usize {
    let mut rng = Lcg(seed);
    let mut matched = 0;
    for _round in 0..8 {
        let mut messages: Vec<ChatMessage> = (0..(rng.next() % 40))
            .map(|_| random_message(&mut rng))
            .collect();
        let mut index = HydrateMatchIndex::new(&messages);
        for _ in 0..1_200 {
            let cm = random_message(&mut rng);
            let linear = messages.iter().position(|e| rule(e, &cm));
            let indexed = index.first_match(&messages, &cm, |e| rule(e, &cm));
            assert_eq!(
                indexed, linear,
                "index disagrees with the linear scan for {cm:?}"
            );
            match linear {
                Some(pos) => {
                    matched += 1;
                    merge_like_hydration(&mut rng, &mut messages[pos], &cm);
                    index.insert(pos, &messages[pos]);
                }
                None => {
                    index.insert(messages.len(), &cm);
                    messages.push(cm);
                }
            }
        }
    }
    matched
}

#[test]
fn index_picks_the_same_message_as_the_linear_scan_for_stored_rows() {
    let matched = run_rounds(hydrate_row_matches, 0x5eed_0001);
    assert!(
        matched > 1_000,
        "the generator must produce many matches, got {matched}"
    );
}

#[test]
fn index_picks_the_same_message_as_the_linear_scan_for_tombstones() {
    let matched = run_rounds(hydrate_tombstone_matches, 0x5eed_0002);
    assert!(
        matched > 500,
        "the generator must produce many matches, got {matched}"
    );
}

#[test]
fn first_match_prefers_the_earliest_position() {
    let a = ChatMessage {
        id: "7000000001".into(),
        text: "ok".into(),
        ts: 1_700_000_000_000,
        ..Default::default()
    };
    let b = ChatMessage {
        id: "out_42".into(),
        text: "ok".into(),
        ts: 1_700_000_000_100,
        ..Default::default()
    };
    let messages = vec![b, a];
    let index = HydrateMatchIndex::new(&messages);
    let row = ChatMessage {
        id: "7000000001".into(),
        client_message_id: "42".into(),
        text: "ok".into(),
        ts: 1_700_000_000_050,
        ..Default::default()
    };
    assert_eq!(
        index.first_match(&messages, &row, |e| hydrate_row_matches(e, &row)),
        Some(0),
        "the `out_` echo comes first in the list, so it wins as before"
    );
}

#[test]
fn ts_close_matches_the_old_five_second_rule() {
    assert!(hydrate_ts_close(0, 0));
    assert!(hydrate_ts_close(5, 5));
    assert!(!hydrate_ts_close(0, 4_000));
    assert!(hydrate_ts_close(10_000, 14_999));
    assert!(!hydrate_ts_close(10_000, 15_000));
    assert!(
        !hydrate_ts_close(i64::MIN, i64::MAX),
        "no overflow on extreme values"
    );
}

#[test]
fn hydrating_near_duplicate_rows_still_merges_them() {
    let store = MessageStore::open(":memory:").unwrap();
    store.conn.execute_batch("BEGIN").unwrap();
    {
        let mut stmt = store
            .conn
            .prepare(
                "INSERT INTO messages (msg_id, thread_id, sender_id, sender_name, text, msg_type, ts, is_outgoing, raw_json)
                 VALUES (?1, 'g1', 'me', 'Tôi', ?2, 'webchat', ?3, 1, '{}')",
            )
            .unwrap();
        for i in 0..2_000_i64 {
            stmt.execute(rusqlite::params![
                format!("{}", 7_000_000_000_i64 + i),
                format!("tin {i}"),
                1_700_000_000_000_i64 + i * 10_000,
            ])
            .unwrap();
        }
        stmt.execute(rusqlite::params!["out_123", "tin 5", 1_700_000_050_200_i64])
            .unwrap();
    }
    store.conn.execute_batch("COMMIT").unwrap();
    let mut thread = Thread {
        id: "g1".into(),
        is_group: true,
        ..Default::default()
    };
    store.hydrate_single_thread(&mut thread, 5_000).unwrap();
    assert_eq!(
        thread.messages.len(),
        2_000,
        "the local echo `out_123` (same text, 0.2 s later) merges into the server row"
    );
}
