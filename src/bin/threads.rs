use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

fn main() {
    let my_arc: Arc<Mutex<i32>> = Arc::new(Mutex::new(1));
    let for_child: Arc<Mutex<i32>> = Arc::clone(&my_arc);

    let handle = thread::spawn(move || {
        for i in 1..=10 {
            if i % 2 == 0 {
                {
                    let mut data: std::sync::MutexGuard<'_, i32> = for_child.lock().unwrap();
                    println!("The value of the arc from CHILD is {:?}", data);
                    *data += 1;
                    // lock released here
                }

                thread::sleep(Duration::from_secs(1));
            }
        }
    });

    for i in 1..=10 {
        if i % 2 != 0 {
            // println!("{i}");
            let data: std::sync::MutexGuard<'_, i32> = my_arc.lock().unwrap();
            println!("The value of the arc from MAIN is {:?}", data);
            drop(data);
            thread::sleep(Duration::from_secs(1));
        }
    }

    handle.join().unwrap();
}
