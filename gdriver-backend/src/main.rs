use std::thread;
use std::time::Duration;

fn main() {
    println!("Hello, world receiverS!");
    receiver().unwrap();
}

fn receiver() -> Result<(), Box<dyn std::error::Error>> {
    println!("receiver");

    let context = zmq::Context::new();
    let responder = context.socket(zmq::REP)?;

    assert!(responder.bind("tcp://*:5555").is_ok());

    let mut msg = zmq::Message::new();
    loop {
        responder.recv(&mut msg, 0)?;
        println!("Received {}", msg.as_str().unwrap());
        thread::sleep(Duration::from_millis(1000));
        responder.send("World", 0)?;
    }
}
