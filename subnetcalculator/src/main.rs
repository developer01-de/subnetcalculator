use clap::{Parser, value_parser};
use comfy_table::Table;
use serde::Serialize;
use std::fs::File;
use std::net::Ipv4Addr;
use xml::common::XmlVersion;
use xml::reader::XmlEvent as ReaderEvent;
use xml::writer::{EmitterConfig, EventWriter};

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
    #[arg(long, value_name = "JSON-File", value_parser = value_parser!(String))]
    json: Option<String>,

    ///Export as XML
    #[arg(long, value_name = "XML-File", value_parser = value_parser!(String))]
    xml: Option<String>,
}

#[derive(Serialize, Clone, Copy)]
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

    let data: Ipdata = find_ip_data(args.ip, args.prefix);

    match args.json {
        Some(filename) => export_json(data, filename),
        None => draw_table(data),
    }

    match args.xml {
        Some(filename) => export_xml(data, filename),
        None => draw_table(data),
    }
}

fn find_ip_data(ipaddress: Ipv4Addr, prefix: u32) -> Ipdata {
    //Subnetmask in bit
    let mask_in_bit: u32 = mask_in_bit(prefix);

    //Subnetmask as IP
    let sm: Ipv4Addr = Ipv4Addr::from(mask_in_bit);

    let bc: Ipv4Addr = find_broadcast(ipaddress, mask_in_bit);
    let ni: Ipv4Addr = find_netid(ipaddress, mask_in_bit);

    Ipdata {
        ip: ipaddress,
        subnetmask: sm,
        netid: ni,
        broadcast: bc,
        multicast: ipaddress.is_multicast(),
        linklocal: ipaddress.is_link_local(),
        lback: ipaddress.is_loopback(),
        documented: ipaddress.is_documentation(),
        private: ipaddress.is_private(),
    }
}

fn mask_in_bit(prefix: u32) -> u32 {
    //Constant values for the basic numbers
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
    //Calculate the netid
    //NetID-IP in bit
    let netid: u32 = u32::from(ip) & subnet_bit;

    //NetID-IP as IP
    let netid_ip: Ipv4Addr = Ipv4Addr::from(netid);
    netid_ip
}

fn draw_table(data: Ipdata) {
    let mut table: Table = Table::new();
    table.set_header(vec!["Data", "Values"]);

    // Types of IP-adresses
    table.add_row_if(
        |_, _| data.ip.is_private(),
        vec!["Private Address", &data.ip.is_private().to_string()],
    );
    table.add_row_if(
        |_, _| data.ip.is_multicast(),
        vec!["Multicast Address", &data.ip.is_multicast().to_string()],
    );
    table.add_row_if(
        |_, _| data.ip.is_link_local(),
        vec!["Link-Local Address", &data.ip.is_link_local().to_string()],
    );
    table.add_row_if(
        |_, _| data.ip.is_loopback(),
        vec!["Loop-Back Address", &data.ip.is_loopback().to_string()],
    );
    table.add_row_if(
        |_, _| data.ip.is_documentation(),
        vec!["Using the IP for:", "Documentations and Examples"],
    );

    // Calculations
    table.add_row(vec!["NetID", &data.netid.to_string()]);
    table.add_row(vec!["Broadcast", &data.broadcast.to_string()]);
    table.add_row(vec!["Subnetmask", &data.subnetmask.to_string()]);

    println!("{}", table);
}

fn export_json(data: Ipdata, file: String) {
    match File::create(format!("/home/user/{file}.json")) {
        Ok(file) => {
            if let Err(err) = serde_json::to_writer_pretty(file, &data) {
                eprintln!("{}", err)
            }
        }
        Err(err) => eprintln!("{}", err),
    }
}

fn export_xml(data: Ipdata, file: String) {
    let xml_string = match serde_xml_rs::to_string(&data) {
        Ok(string) => string,
        Err(err) => {
            eprintln!("Error in serialization to xml: {}", err);
            return;
        }
    };

    let file = match File::create(format!("/home/user/{file}.xml")) {
        Ok(file) => file,
        Err(err) => {
            eprintln!("Error by creating file: {}", err);
            return;
        }
    };

    let config = EmitterConfig::new()
        .perform_indent(true)
        .indent_string("  "); //2 Spaces per level

    let mut writer = config.create_writer(file);

    let mut reader = xml::reader::EventReader::new(xml_string.as_bytes());
    loop {
        match reader.next() {
            Ok(event) => {
                let is_end = matches!(event, xml::reader::XmlEvent::EndDocument);
                if let Some(writer_event) = event.as_writer_event()
                    && let Err(err) = writer.write(writer_event)
                {
                    eprintln!("Error writing XML: {}", err);
                    break;
                }

                if is_end {
                    break;
                }
            }

            Err(err) => {
                eprintln!("Error parsing XML: {}", err);
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IP: Ipv4Addr = Ipv4Addr::new(192, 168, 168, 15);

    #[test]
    fn calculate_netid() {
        // 32 prefix
        assert_eq!(
            find_netid(IP, mask_in_bit(32)),
            Ipv4Addr::new(192, 168, 168, 15)
        );

        // 0 prefix
        assert_eq!(find_netid(IP, mask_in_bit(0)), Ipv4Addr::new(0, 0, 0, 0));

        // 24 prefix
        assert_eq!(
            find_netid(IP, mask_in_bit(24)),
            Ipv4Addr::new(192, 168, 168, 0)
        )
    }

    #[test]
    fn calculate_broadcast() {
        // 32 prefix
        assert_eq!(
            find_broadcast(IP, mask_in_bit(32)),
            Ipv4Addr::new(192, 168, 168, 15)
        );

        // 0 prefix
        assert_eq!(
            find_broadcast(IP, mask_in_bit(0)),
            Ipv4Addr::new(255, 255, 255, 255)
        );

        // 24 prefix
        assert_eq!(
            find_broadcast(IP, mask_in_bit(24)),
            Ipv4Addr::new(192, 168, 168, 255)
        )
    }
}
