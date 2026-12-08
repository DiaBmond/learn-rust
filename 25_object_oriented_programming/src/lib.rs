pub mod blog;
pub mod blog_typed;
pub mod gui;
#[derive(Default)]
pub struct AveragedCollection {
    list: Vec<i32>,
    average: f64,
}

impl AveragedCollection {
    // Add a value and update the cached average.
    pub fn add(&mut self, value: i32) {
        self.list.push(value);
        self.update_average();
    }

    // Remove a value and update the cached average.
    pub fn remove(&mut self) -> Option<i32> {
        let result = self.list.pop();

        match result {
            Some(value) => {
                self.update_average();
                Some(value)
            }
            None => None,
        }
    }

    // Return the cached average.
    pub fn average(&self) -> f64 {
        self.average
    }

    // Recalculate the average internally.
    fn update_average(&mut self) {
        let total: i32 = self.list.iter().sum();
        self.average = total as f64 / self.list.len() as f64;
    }
}
