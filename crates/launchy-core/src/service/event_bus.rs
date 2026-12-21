use crate::model::{EventKind, LaunchyEvent};
use crate::{LaunchyError, Result};
use std::sync::Mutex;

#[derive(Debug, Default)]
pub struct EventBus {
    events: Mutex<Vec<LaunchyEvent>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn publish(&self, kind: EventKind, message: impl Into<String>) -> Result<LaunchyEvent> {
        let event = LaunchyEvent::new(kind, message);
        let mut events = self
            .events
            .lock()
            .map_err(|_| LaunchyError::State("event lock poisoned".into()))?;
        events.push(event.clone());
        Ok(event)
    }

    pub fn events(&self) -> Result<Vec<LaunchyEvent>> {
        let events = self
            .events
            .lock()
            .map_err(|_| LaunchyError::State("event lock poisoned".into()))?;
        Ok(events.clone())
    }

    pub fn clear(&self) -> Result<()> {
        let mut events = self
            .events
            .lock()
            .map_err(|_| LaunchyError::State("event lock poisoned".into()))?;
        events.clear();
        Ok(())
    }
}
