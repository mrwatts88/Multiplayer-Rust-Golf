use std::{
    sync::mpsc,
    thread::{self, JoinHandle},
    time::Duration,
};

fn main() {
    // comms through messages (channel)
    let (tx, rx) = mpsc::channel::<i32>();

    let child: JoinHandle<i32> = thread::spawn(move || {
        for i in 1..101 {
            tx.send(i).unwrap();
            println!("Sentd {i}");
            thread::sleep(Duration::from_secs(1));
        }

        1
    });
    let cousin: JoinHandle<i32> = thread::spawn(move || {
        for x in rx {
            println!("Received {x} from child thread");
        }

        2
    });

    let child_res: i32 = child.join().unwrap();
    let cousin_res: i32 = cousin.join().unwrap();

    println!("Returned rom child: {child_res} | Returned from cousin: {cousin_res}");
}
