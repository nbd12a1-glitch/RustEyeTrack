use std::sync::Mutex;

/// Single-slot mailbox. A producer replaces unread frames rather than building a queue.
pub struct Latest<T>(Mutex<Option<T>>);
impl<T> Default for Latest<T> {
    fn default() -> Self { Self(Mutex::new(None)) }
}
impl<T> Latest<T> {
    pub fn publish(&self, value: T) {
        let old = self.0.lock().expect("mailbox poisoned").replace(value);
        drop(old);
    }
    pub fn take(&self) -> Option<T> {
        self.0.lock().expect("mailbox poisoned").take()
    }
}
