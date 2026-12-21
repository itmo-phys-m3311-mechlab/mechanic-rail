use std::sync::{Arc, Weak};

use log::warn;
use tokio::sync::SetOnce;

#[derive(Debug, Clone)]
pub struct CtrlC(Weak<SetOnce<()>>);

impl CtrlC {
    pub fn new() -> Self {
        let handler = Arc::new(SetOnce::new());
        let clone = Arc::downgrade(&handler);
        tokio::spawn(async move {
            tokio::signal::ctrl_c()
                .await
                .expect("Ctrl+C handler failed");

            warn!("Received interrupt");

            handler
                .set(())
                .expect("Ctrl+C event set outside of handler");
        });
        Self(clone)
    }

    pub async fn wait(&self) {
        if let Some(handle) = self.0.upgrade() {
            handle.wait().await;
        };
    }
}
