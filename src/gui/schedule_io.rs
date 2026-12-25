//! Serialize scheduler edits and snapshots off the UI thread.
use super::*;
use crate::scheduler::{self, ScheduledMessage};

/// Mutations carry the identifiers shown to the user, never a live UI selection.
pub enum Action {
    Refresh,
    Cancel(i64),
    SendNow(i64),
    Save {
        edit: Option<i64>,
        thread: String,
        name: String,
        group: bool,
        text: String,
        at: i64,
    },
}

/// Account and generation are captured before crossing either queue.
pub struct Request {
    account: String,
    epoch: u64,
    action: Action,
}

/// A committed save must remain distinguishable from a failed subsequent refresh.
#[derive(Default)]
pub struct Outcome {
    items: Option<Vec<ScheduledMessage>>,
    notice: Option<String>,
    saved: Option<(String, String, Option<i64>)>,
}

impl ZaloGuiApp {
    pub(super) fn reset_schedule(&mut self) {
        self.scheduled_items.clear();
        self.schedule_editing_id = None;
        self.schedule_saving = false;
        self.schedule_modal_open = false;
        self.schedule_custom_input.clear();
    }

    pub(super) fn refresh_scheduled_items(&mut self) {
        self.queue_schedule(Action::Refresh);
    }

    pub(super) fn queue_schedule(&mut self, action: Action) {
        let saving = matches!(action, Action::Save { .. });
        if (saving && self.schedule_saving) || !crate::account_manager::is_safe_uin(&self.user_uin)
        {
            return;
        }
        let req = Request {
            account: self.user_uin.clone(),
            epoch: self.active_account_epoch,
            action,
        };
        if WORKER_TX
            .get()
            .is_some_and(|tx| tx.send(WorkerCmd::Schedule(req)).is_ok())
        {
            self.schedule_saving |= saving;
        } else {
            self.show_toast("Không kết nối được với bộ hẹn giờ");
        }
    }

    pub(super) fn schedule_finished(&mut self, epoch: u64, saving: bool, result: Outcome) {
        if epoch != self.active_account_epoch || epoch != crate::account_manager::account_epoch() {
            return;
        }
        if saving {
            self.schedule_saving = false;
        }
        if let Some(items) = result.items {
            self.scheduled_items = items;
        }
        if let Some((thread, text, edit)) = result.saved {
            if self
                .threads
                .get(self.selected_thread_index)
                .is_some_and(|t| t.id == thread)
                && self.schedule_editing_id == edit
                && self.input_message == text
            {
                self.input_message.clear();
                self.schedule_editing_id = None;
            }
        }
        if let Some(notice) = result.notice {
            self.show_toast(notice);
        }
    }
}

impl Request {
    fn apply(self) -> Outcome {
        let mut result = Outcome::default();
        if self.account != crate::account_manager::active_uin()
            || self.epoch != crate::account_manager::account_epoch()
        {
            return result;
        }
        let db = crate::store::db_path_for_account(&self.account);
        let now = crate::login::unix_now();
        result.notice = match self.action {
            Action::Refresh => None,
            Action::Cancel(id) => Some(scheduler::cancel_result_message(
                &scheduler::cancel_scheduled_message(&db, id),
            )),
            Action::SendNow(id) => {
                Some(match scheduler::expedite_scheduled_message(&db, id, now) {
                    Ok(true) => "Đã yêu cầu gửi ngay tin nhắn hẹn giờ".into(),
                    Ok(false) => "Tin nhắn đang gửi hoặc không còn trong hàng đợi".into(),
                    Err(_) => "Không thể chuyển lịch sang gửi ngay".into(),
                })
            }
            Action::Save {
                edit,
                thread,
                name,
                group,
                text,
                at,
            } => {
                let op = match edit {
                    Some(id) => scheduler::update_scheduled_message(&db, id, &text, at),
                    None => scheduler::schedule_message(&db, &thread, &name, group, &text, at, now)
                        .map(|_| true),
                };
                Some(match op {
                    Ok(true) => {
                        result.saved = Some((thread, text, edit));
                        let time = scheduler::format_schedule_time(at);
                        if edit.is_some() {
                            format!("✅ Đã cập nhật lịch gửi lúc {time}")
                        } else {
                            format!("✅ Đã hẹn giờ gửi tới {name} lúc {time}")
                        }
                    }
                    Ok(false) => "Tin nhắn đang gửi hoặc không còn trong hàng đợi".into(),
                    Err(_) => {
                        "Không lưu được lịch gửi. Hãy kiểm tra lại thời gian và thử lại.".into()
                    }
                })
            }
        };
        match scheduler::list_pending_scheduled(&db, None) {
            Ok(items) => result.items = Some(items),
            Err(_) => {
                result.notice = Some(format!(
                    "{} Không tải được danh sách hẹn giờ.",
                    result.notice.unwrap_or_default()
                ))
            }
        }
        result
    }

    pub(super) fn reject(&self) -> GuiEvent {
        GuiEvent::ScheduleFinished(
            self.epoch,
            matches!(self.action, Action::Save { .. }),
            Outcome {
                notice: Some("Bộ hẹn giờ đang bận. Hãy thử lại.".into()),
                ..Default::default()
            },
        )
    }
}

pub(super) fn start(tx: GuiTx) -> tokio::sync::mpsc::Sender<Request> {
    let (jobs, mut rx) = tokio::sync::mpsc::channel::<Request>(16);
    tokio::spawn(async move {
        while let Some(req) = rx.recv().await {
            let epoch = req.epoch;
            let saving = matches!(req.action, Action::Save { .. });
            let result = tokio::task::spawn_blocking(move || req.apply())
                .await
                .unwrap_or_else(|_| Outcome {
                    notice: Some("Tác vụ hẹn giờ bị gián đoạn".into()),
                    ..Default::default()
                });
            if tx
                .send(GuiEvent::ScheduleFinished(epoch, saving, result))
                .is_err()
            {
                break;
            }
        }
    });
    jobs
}
