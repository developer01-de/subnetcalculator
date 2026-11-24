use std::net::Ipv4Addr;
use clap::{Parser, value_parser};
use comfy_table::Table;
use serde::Serialize;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    ///IP address of subnet
    #[arg(short, long)]
    ip: Ipv4Addr,

    ///Prefix of subnetmask
    #[arg(short, long, value_parser = value_parser!(u32).range(0..=32),
    default_value_t = 24)]
    prefix: u32,

    ///Export as JSON
    #[arg(long, value_name = "JSON-File")]
    json: Option<String>,
}

#[derive(Serialize)]
struct Ipdata {
    ip: Ipv4Addr,
    subnetmask: Ipv4Addr,
    netid: Ipv4Addr,
    broadcast: Ipv4Addr,
    multicast: bool,
    linklocal: bool,
    lback: bool,
    documented: bool,
    private: bool,
}


fn main() {
    let args = Args::parse();


    find_ip_data(args.ip, args.prefix);
}

fn find_ip_data(ip: Ipv4Addr, prefix: u32) {

    //Subnetmask in bit
    let mask_in_bit: u32 = mask_in_bit(prefix);


    //Subnetmask as IP
    let subnetmask: Ipv4Addr = Ipv4Addr::from(mask_in_bit);
    
    let broadcast: Ipv4Addr = find_broadcast(ip, mask_in_bit);
    let netid: Ipv4Addr = find_netid(ip, mask_in_bit);

    let data = Ipdata {
        ip: ip,
        subnetmask: subnetmask,
        netid: netid,
        broadcast: broadcast,
        multicast: ip.is_multicast(),
        linklocal: ip.is_link_local(),
        lback: ip.is_loopback(),
        documented: ip.is_documentation(),
        private: ip.is_private(),
    };

    draw_table(ip, netid, broadcast, subnetmask);
}

fn mask_in_bit(prefix: u32) -> u32 {
    //Constant Values for the basic numbers
    const MAX_PREFIX: u32 = 32;
    let custom_hostbits: u32 = MAX_PREFIX - prefix;
        
    //Subnetmask in bit
    let mask_in_bit: u32 = if custom_hostbits == MAX_PREFIX { 
        0
    } else {
        u32::MAX << custom_hostbits
    };
    mask_in_bit
}

fn find_broadcast(ip: Ipv4Addr, subnet_bit: u32) -> Ipv4Addr {
    //Calculate the broadcast
    //Broadcast-IP in bit
    let broadcast_in_bit = u32::from(ip) | !subnet_bit;

    //Broadcast as IP
    let broadcast_ip: Ipv4Addr = Ipv4Addr::from(broadcast_in_bit);
    broadcast_ip 
}

fn find_netid(ip: Ipv4Addr, subnet_bit: u32) -> Ipv4Addr {
    //NetID-IP in Bit
    let netid: u32 = u32::from(ip) & subnet_bit;

    //NetID-IP as IP
    let netid_ip: Ipv4Addr = Ipv4Addr::from(netid);
    netid_ip
}

fn draw_table(ip: Ipv4Addr, netid: Ipv4Addr, broadcast: Ipv4Addr, subnetmask: Ipv4Addr) {
    let mut table: Table = Table::new();
    table.set_header(vec!["Data", "Values"]);

    // Types of IP-adresses
    table.add_row_if(|_, _| ip.is_private(), vec!["Private Address", &ip.is_private().to_string()]);
    table.add_row_if(|_, _| ip.is_multicast(), vec!["Multicast Address", &ip.is_multicast().to_string()]);
    table.add_row_if(|_, _| ip.is_link_local(), vec!["Link-Local Address", &ip.is_link_local().to_string()]);
    table.add_row_if(|_, _| ip.is_loopback(), vec!["Loop-Back Address", &ip.is_loopback().to_string()]);
    table.add_row_if(|_,_| ip.is_documentation(), vec!["Using the IP for:", "Documentations and Examples"] );

    // Calculations
    table.add_row(vec!["NetID", &netid.to_string()]);
    table.add_row(vec!["Broadcast", &broadcast.to_string()]);
    table.add_row(vec!["Subnetmask", &subnetmask.to_string()]);

    println!("{}", table);
}


#[cfg(test)]
mod tests {
    use super::*;

    const IP: Ipv4Addr = Ipv4Addr::new(192, 168, 168, 15);

    #[test]
    fn calculate_netid() {

        // 32 Prefix
        assert_eq!(            
            find_netid(IP, mask_in_bit(32)),
            Ipv4Addr::new(192, 168, 168, 15)
        );

        // 0 Prefix
        assert_eq!(            
            find_netid(IP, mask_in_bit(0)),
            Ipv4Addr::new(0, 0, 0, 0)
        );

        // 24 Prefix
        assert_eq!(
            find_netid(IP, mask_in_bit(24)),
            Ipv4Addr::new(192, 168, 168, 0)
        )
    }

    #[test]
    fn calculate_broadcast() {

        // 32 Prefix
        assert_eq!(
            find_broadcast(IP, mask_in_bit(32)),
            Ipv4Addr::new(192, 168, 168, 15)
        );

        // 0 Prefix
        assert_eq!(
            find_broadcast(IP, mask_in_bit(0)),
            Ipv4Addr::new(255, 255, 255, 255)
        );

        // 24 Prefix
        assert_eq!(
            find_broadcast(IP, mask_in_bit(24)),
            Ipv4Addr::new(192, 168, 168, 255)
        )
    }
}
