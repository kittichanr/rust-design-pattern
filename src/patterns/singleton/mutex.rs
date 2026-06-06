use std::sync::Mutex;

pub static ARRAY: Mutex<Vec<i32>> = Mutex::new(Vec::new());

pub fn do_a_call() {
    ARRAY.lock().unwrap().push(1);
}
