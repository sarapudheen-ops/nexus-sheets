use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct CalculationThrottle {
    #[allow(dead_code)]
    max_concurrent: usize,
    #[allow(dead_code)]
    active: Arc<Mutex<usize>>,
    #[allow(dead_code)]
    batch_size: usize,
}

impl CalculationThrottle {
    pub fn new(max_concurrent: usize, batch_size: usize) -> Self {
        Self {
            max_concurrent,
            active: Arc::new(Mutex::new(0)),
            batch_size,
        }
    }

    #[allow(dead_code)]
    pub fn wait_for_slot(&self) {
        loop {
            let active = self.active.lock().unwrap();
            if *active < self.max_concurrent {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        *self.active.lock().unwrap() += 1;
    }

    #[allow(dead_code)]
    pub fn release_slot(&self) {
        *self.active.lock().unwrap() -= 1;
    }

    #[allow(dead_code)]
    pub fn batch_size(&self) -> usize {
        self.batch_size
    }

    #[allow(dead_code)]
    pub fn set_batch_size(&mut self, size: usize) {
        self.batch_size = size;
    }

    #[allow(dead_code)]
    pub fn set_max_concurrent(&mut self, max: usize) {
        self.max_concurrent = max;
    }
}
