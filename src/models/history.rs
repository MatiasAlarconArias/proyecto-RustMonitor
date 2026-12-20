use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

pub const LIMIT: usize = 60;
pub const WINDOW: Duration = Duration::from_secs(60);

pub struct Sample {
    pub at: Instant,
    pub value: Option<f32>,
}

pub fn ram_percent(memory: Option<(f64, f64)>) -> Option<f32> {
    let (used, total) = memory?;
    (total.is_finite() && total > 0.0 && (0.0..=total).contains(&used))
        .then(|| (used / total * 100.0) as f32)
}

pub struct History(VecDeque<Sample>);
impl Default for History {
    fn default() -> Self {
        Self(VecDeque::with_capacity(LIMIT))
    }
}

impl History {
    pub fn push(&mut self, sample: Sample) -> bool {
        if self.0.back().is_some_and(|s| s.at >= sample.at) {
            return false;
        }
        while self.0.len() >= LIMIT || self.0.front().is_some_and(|s| sample.at - s.at > WINDOW) {
            self.0.pop_front();
        }
        self.0.push_back(sample);
        true
    }

    pub fn samples(&self) -> impl DoubleEndedIterator<Item = &Sample> {
        self.0.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(at: Instant) -> Sample {
        Sample {
            at,
            value: Some(0.0),
        }
    }

    #[test]
    fn preserves_zero_and_absence() {
        let mut h = History::default();
        let now = Instant::now();
        assert!(h.push(sample(now)));
        let first = h.samples().next().unwrap();
        assert_eq!(first.at, now);
        assert_eq!(first.value, Some(0.0));
        assert!(h.push(Sample {
            at: now + Duration::from_secs(1),
            value: None
        }));
        assert_eq!(h.samples().next_back().unwrap().value, None);
    }

    #[test]
    fn bounds_count_before_allocating() {
        let mut h = History::default();
        let now = Instant::now();
        let capacity = h.0.capacity();
        for i in 0..=120 {
            h.push(sample(now + Duration::from_millis(i * 500)));
        }
        assert_eq!(h.samples().count(), 60);
        assert_eq!(h.0.capacity(), capacity);
        assert_eq!(
            h.samples().next().unwrap().at,
            now + Duration::from_millis(30500)
        );
    }

    #[test]
    fn expires_sparse_samples() {
        let mut h = History::default();
        let now = Instant::now();
        for i in [0, 60, 61] {
            h.push(sample(now + Duration::from_secs(i)));
        }
        assert_eq!(
            h.samples()
                .map(|s| (s.at - now).as_secs())
                .collect::<Vec<_>>(),
            [60, 61]
        );
    }

    #[test]
    fn rejects_duplicate_and_older_timestamps() {
        let mut h = History::default();
        let now = Instant::now();
        assert!(h.push(sample(now + WINDOW)));
        assert!(!h.push(sample(now + WINDOW)));
        assert!(!h.push(sample(now)));
        assert_eq!(h.samples().count(), 1);
    }

    #[test]
    fn computes_valid_ram_only() {
        assert_eq!(ram_percent(Some((3.0, 8.0))), Some(37.5));
        for pair in [None, Some((0., 0.)), Some((9., 8.)), Some((f64::NAN, 8.))] {
            assert_eq!(ram_percent(pair), None);
        }
    }
}
