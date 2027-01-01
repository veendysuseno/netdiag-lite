use clap::{Parser, Subcommand};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

#[derive(Parser)]
#[command(name = "netdiag", version, about = "Simple DNS and TCP connectivity diagnostics")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Resolve a hostname to IP addresses.
    Dns { host: String },
    /// Test a TCP connection to HOST:PORT with a timeout.
    Tcp {
        host: String,
        port: u16,
        #[arg(short, long, default_value_t = 3)]
        timeout: u64,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Dns { host } => {
            let query = format!("{host}:0");
            match query.to_socket_addrs() {
                Ok(addresses) => {
                    let found: Vec<_> = addresses.map(|a| a.ip()).collect();
                    if found.is_empty() {
                        eprintln!("No addresses returned for {host}");
                        std::process::exit(1);
                    }
                    println!("DNS results for {host}:");
                    for ip in found {
                        println!("  {ip}");
                    }
                }
                Err(err) => {
                    eprintln!("DNS lookup failed for {host}: {err}");
                    std::process::exit(1);
                }
            }
        }
        Command::Tcp { host, port, timeout } => {
            let endpoint = format!("{host}:{port}");
            let timeout = Duration::from_secs(timeout);
            match endpoint.to_socket_addrs() {
                Ok(addresses) => {
                    let mut connected = false;
                    for address in addresses {
                        match TcpStream::connect_timeout(&address, timeout) {
                            Ok(_) => {
                                println!("Connected successfully to {address}");
                                connected = true;
                                break;
                            }
                            Err(err) => eprintln!("Could not connect to {address}: {err}"),
                        }
                    }
                    if !connected {
                        std::process::exit(1);
                    }
                }
                Err(err) => {
                    eprintln!("Could not resolve {endpoint}: {err}");
                    std::process::exit(1);
                }
            }
        }
    }
}
