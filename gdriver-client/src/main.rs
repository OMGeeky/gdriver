use gdriver_common::settings::ZmqConnectionSettings;
fn main() {
    println!("Hello, world sender!");
    sender().unwrap();
}

fn sender() -> Result<(), Box<dyn std::error::Error>> {
    println!("sender");
    let zmq_settings = ZmqConnectionSettings::default();
    println!("Connecting to hello world server...\n");

    let context = zmq::Context::new();
    let requester = context.socket(zmq::REQ)?;
    let endpoint = format!("tcp://localhost:{}", zmq_settings.port);
    assert!(requester.connect(&endpoint).is_ok());

    let mut msg = zmq::Message::new();

    for request_nbr in 0..10 {
        println!("Sending Hello {}...", request_nbr);
        requester.send("Hello", 0)?;

        requester.recv(&mut msg, 0)?;
        println!("Received World {}: {}", msg.as_str().unwrap(), request_nbr);
    }
    Ok(())
}
mod filesystem;
