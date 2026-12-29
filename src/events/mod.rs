pub mod agent_caps;

use std::collections::VecDeque;

const MAX_EVENTS: usize = 250;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    FileSaved,
    LiveStageStarted,
    LiveStageStopped,
    AndroidDeviceDetected,
    WizardCompleted,
    DbQueryExecuted,
    ErrorRaised,
}

#[derive(Clone, Debug)]
pub struct IdeEvent {
    pub seq: u64,
    pub kind: EventKind,
    pub source: String,
    pub message: String,
}

#[derive(Default)]
pub struct EventBus {
    next_seq: u64,
    history: VecDeque<IdeEvent>,
}

impl EventBus {
    pub fn emit(&mut self, kind: EventKind, source: impl Into<String>, message: impl Into<String>) {
        self.next_seq += 1;
        if self.history.len() >= MAX_EVENTS {
            self.history.pop_front();
        }
        self.history.push_back(IdeEvent {
            seq: self.next_seq,
            kind,
            source: source.into(),
            message: message.into(),
        });
    }

    pub fn recent(&self, limit: usize) -> Vec<&IdeEvent> {
        self.history.iter().rev().take(limit).collect()
    }

    pub fn len(&self) -> usize {
        self.history.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_bus_keeps_order_and_cap() {
        let mut bus = EventBus::default();
        for i in 0..(MAX_EVENTS + 15) {
            bus.emit(EventKind::FileSaved, "editor", format!("save-{i}"));
        }
        assert_eq!(bus.len(), MAX_EVENTS);
        let last = bus.recent(1)[0];
        assert_eq!(last.message, format!("save-{}", MAX_EVENTS + 14));
    }
}
