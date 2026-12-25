use dotenvy;
use std::{env, net::TcpListener};


const ADDRESS: &str = "127.0.0.1";


fn main() {
    let logical_cpus = num_cpus::get();
    let physical_cpus = num_cpus::get_physical();
    println!("CPU threads: {}", logical_cpus);
    println!("CPU cores: {}", physical_cpus);
    
    match dotenvy::dotenv() {
        Ok(_) => {
            println!("Env file found!");
            
            match env::var("MODE") {
                Ok(mode) => {
                    println!("Starting load balancer in {} mode", mode);
                    
                    match env::var("PORT"){
                        Ok(port) => {
                            if mode == "TCP" {
                                let tcp_listener = TcpListener::bind(
                                    format!("{}:{}", ADDRESS, port)
                                ).expect("Failed to bind to TCP listener");
                            } else {
                                println!("");
                            }
                        },
                        Err(_) => panic!("Missing env variable PORT"),
                    }
                },
                Err(_) => panic!("Missing env variable MODE (tcp/http)"),
            }
        },
        Err(_) => panic!("Missing .env file!")
    }
}