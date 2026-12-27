use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

/// Detached tasks inside their cancellation grace period. A status reader that
/// sees the signalled process gone must not record it as a natural exit.
#[derive(Clone, Default)]
pub(super) struct Cancelling(Arc<Mutex<HashSet<String>>>);

/// Ends the claim even when the cancelling caller is dropped mid-grace.
pub(super) struct CancelClaim {
    owner: Cancelling,
    task_id: Option<String>,
}

impl Cancelling {
    pub(super) fn claim(&self, task_id: &str) -> CancelClaim {
        let added = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(task_id.to_owned());
        CancelClaim {
            owner: self.clone(),
            task_id: added.then(|| task_id.to_owned()),
        }
    }

    pub(super) fn contains(&self, task_id: &str) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(task_id)
    }
}

impl Drop for CancelClaim {
    fn drop(&mut self) {
        if let Some(task_id) = &self.task_id {
            self.owner
                .0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(task_id);
        }
    }
}
