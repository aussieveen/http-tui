use std::time::Duration;

use crossterm::event::{Event as CrosstermEvent, EventStream};
use futures::{FutureExt, StreamExt};
use tokio::sync::mpsc;

use super::event::Event;

const TICK_RATE: Duration = Duration::from_millis(200);

pub struct EventHandler {
    rx: mpsc::UnboundedReceiver<Event>,
    tx: mpsc::UnboundedSender<Event>,
}

impl EventHandler {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let sender = tx.clone();
        tokio::spawn(async move {
            let mut reader = EventStream::new();
            let mut tick = tokio::time::interval(TICK_RATE);
            loop {
                let tick_delay = tick.tick().fuse();
                let crossterm_event = reader.next().fuse();
                tokio::select! {
                    _ = tick_delay => {
                        let _ = sender.send(Event::Tick);
                    }
                    Some(Ok(event)) = crossterm_event => {
                        let _ = sender.send(Event::Crossterm(event));
                    }
                }
            }
        });
        Self { tx, rx }
    }

    pub fn sender(&self) -> super::sender::EventSender {
        super::sender::EventSender::new(self.tx.clone())
    }

    pub async fn next(&mut self) -> color_eyre::Result<Event> {
        self.rx
            .recv()
            .await
            .ok_or_else(|| color_eyre::eyre::eyre!("event channel closed"))
    }
}
