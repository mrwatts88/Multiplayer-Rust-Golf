// https://doc.rust-lang.org/std/collections/hash_map/struct.HashMap.html
// hashmap hasher (algo) can be changed
// keys must impl Eq and Hash, which can often be achieved with
// #[derive(PartialEq, Eq, Hash)]

use std::collections::HashMap;

fn main() {
    // let map = HashMap::<&str, &str>::new();

    // can't do shit with this if not mut
    let mut map: HashMap<i32, String> = HashMap::new();

    // insert into map
    map.insert(1, "one_val".to_string());
    map.insert(2, "two_val".to_string());

    let key: i32 = 1;

    // need to define this before using in unwrap_or
    // or it will be 'dropped while borrowed'
    let def: String = String::from("missing");

    // check if value is in the map
    let contains: bool = map.contains_key(&key);

    {
        // get ref to value via Option
        // this creates an immut borrow
        let val: &String = map.get(&key).unwrap_or(&def);
        println!("contains: {} | key={}, val={}", contains, key, val);
    }

    println!("Is 2 in the map? {}", map.contains_key(&2));

    // remove entry by key and get the value if present (Option)
    // this creates a mut borrow
    let removed_val: Option<String> = map.remove(&2);

    match removed_val {
        Some(v) => println!("Removed: {}", v),
        None => println!("Value was not in the map"),
    }

    println!("Is 2 in the map? {}", map.contains_key(&2));

    // can access with [], but will panic if doesn't exist
    // using .get() returns Option

    // can iterate over entries
    // this creates an immut borrow but is dropped after loop
    // could not remove or set within loop for example
    for (k, v) in &map {
        println!("k: {}, v: {}", k, v);
    }

    // can init from array
    let mut map2: HashMap<i32, bool> = HashMap::from([(9, false), (8, true)]);
    println!("Size of map: {}", map2.len());

    // can also get a mut ref to a val
    println!("key: 9, val: {}", map2.get(&9).unwrap()); // false
    let mut_ref: Option<&mut bool> = map2.get_mut(&9);
    *mut_ref.unwrap() = true;
    println!("key: 9, val: {}", map2.get(&9).unwrap()); // true

    // the above is an ugly way to do this though, can use 'if let'
    println!("key: 8, val: {}", map2.get(&8).unwrap()); // true
    if let Some(v) = map2.get_mut(&8) {
        *v = false;

        println!("key: 8, val: {}", map2.get(&8).unwrap()); // false

        // *v = false; // would cause above line to break because mut borrow still alive
    }
    println!("key: 8, val: {}", map2.get(&8).unwrap()); // false

    // to make HashMaps easier to deal with without worrying about ownership,
    // we can use the Entry API to perform gets and sets in single or chained operations
    let v = map2.entry(7).or_insert(false);
    println!("v: {}", v); // false (from the default insert)

    // also returns a mut ref to the value
    *v = true;
    println!("v: {}", v); // true
    // next line won't work because the line after holds the mut borrow
    // println!("v: {}", map2.get(&7).unwrap());
    println!("v: {}", v); // true

    // or_insert_with takes a fn that returns a val instead of the val directly

    // often we want to modify a value in a hashmap
    // we see above we could get a mut borrow
    // we could also use entry and or_insert like immmediately above, then modify
    // but there is a nicer way

    let x = map2.entry(6).and_modify(|existing| *existing = false);

    // notice x is an Entry, which isn't really 'complete'
    // we need to operate on it. Can't even just get the value from it.
    // so use an or_insert* or an or_default (will insert the default for the type)
    // these will then return the value (which may have just been inserted by these mentioned methods, or not)
    println!("x: {}", x.or_default()); // false (from the default insert)

    map2.insert(5, true);

    // its of course more common to chain them
    let x: &mut bool = map2
        .entry(5)
        .and_modify(|v| {
            *v = !*v;
        })
        .or_insert(true); // this won't run because we've already inserted 5

    println!("x: {}", x);
}
