// Asuswrt Configs Deobfuscator by BigNerd95
// Rust port

use anyhow::{anyhow, Context, Result};
use clap::{Parser, Subcommand};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;

const VALID_PROFILES: [&[u8; 4]; 4] = [b"HDR1", b"HDR2", b"N55U", b"AC55"];

#[derive(Debug)]
struct HeaderInfo {
    profile: String,
    body_length: u32,
    randkey: Option<u8>,
}

#[derive(Serialize, Deserialize)]
struct JsonConfig {
    #[serde(rename = "PROFILE")]
    profile: String,
    #[serde(rename = "SETTINGS")]
    settings: BTreeMap<String, String>,
}

#[derive(Parser)]
#[command(name = "awrtconf")]
#[command(about = "** Asuswrt Configs Deobfuscator by BigNerd95 **")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Display config file information
    Info {
        /// Input config file
        #[arg(short, long, value_name = "INPUT_FILE")]
        input: PathBuf,
    },
    /// Dump config to JSON format
    Dump {
        /// Input config file
        #[arg(short, long, value_name = "INPUT_FILE")]
        input: PathBuf,
        /// Output JSON file
        #[arg(short, long, value_name = "OUTPUT_FILE")]
        output: PathBuf,
    },
    /// Pack JSON config back to binary format
    Pack {
        /// Input JSON file
        #[arg(short, long, value_name = "INPUT_FILE")]
        input: PathBuf,
        /// Output config file
        #[arg(short, long, value_name = "OUTPUT_FILE")]
        output: PathBuf,
        /// Force plaintext (HDR1) format
        #[arg(short, long)]
        plain: bool,
    },
}

fn deobfuscate_body(body_data: &[u8], randkey: u8) -> Vec<u8> {
    let offset = 0xFF_u16 + randkey as u16;

    body_data
        .iter()
        .map(|&byte| {
            if byte >= 0xFD {
                // chars equal to randkey or randkey+1 or randkey+2 lost
                0x00
            } else if byte < randkey {
                // recover chars with ascii < randkey
                (offset - byte as u16 - 0x0100) as u8
            } else {
                (offset - byte as u16) as u8
            }
        })
        .collect()
}

fn obfuscate_body(body_data: &[u8], randkey: u8) -> Vec<u8> {
    let offset = 0xFF_u16 + randkey as u16;
    let mut rng = rand::thread_rng();

    body_data
        .iter()
        .map(|&byte| {
            if byte == 0x00 {
                // chars equal to randkey or randkey+1 or randkey+2 will be lost
                0xFD + rng.gen_range(0..=2)
            } else if byte < randkey {
                // avoid overflow for chars with ascii < randkey
                (offset - byte as u16 - 0x0100) as u8
            } else {
                (offset - byte as u16) as u8
            }
        })
        .collect()
}

fn parse_header(header_data: &[u8]) -> Result<HeaderInfo> {
    if header_data.len() != 8 {
        return Err(anyhow!("ERROR! File too short"));
    }

    let profile_bytes: [u8; 4] = header_data[0..4].try_into()?;

    // Check if profile is valid
    let is_valid = VALID_PROFILES.iter().any(|&valid| {
        valid[..4] == profile_bytes[..4] || (valid == b"AC55" && &profile_bytes == b"AC55")
        // AC55U case
    });

    if !is_valid && &profile_bytes != b"AC55" {
        // Also check for AC55U specifically
        let profile_str = String::from_utf8_lossy(&profile_bytes);
        if !profile_str.starts_with("HDR")
            && !profile_str.starts_with("N55")
            && !profile_str.starts_with("AC55")
        {
            return Err(anyhow!("ERROR! Header unknown: {:?}", profile_bytes));
        }
    }

    let profile = String::from_utf8_lossy(&profile_bytes).to_string();
    let length_bytes: [u8; 4] = header_data[4..8].try_into()?;
    let length_value = u32::from_le_bytes(length_bytes);

    let (body_length, randkey) = if profile == "HDR1" {
        (length_value, None)
    } else {
        // Remove randkey to get length (3 bytes for length, 1 byte for randkey)
        let body_len = length_value & 0x00FFFFFF;
        let rkey = (length_value >> 24) as u8;
        (body_len, Some(rkey))
    };

    Ok(HeaderInfo {
        profile,
        body_length,
        randkey,
    })
}

fn create_header(length: u32, profile: &str, randkey: u8) -> Result<Vec<u8>> {
    let profile_bytes = profile.as_bytes();

    // Validate profile
    let is_valid = VALID_PROFILES
        .iter()
        .any(|&valid| profile_bytes.len() >= 4 && valid[..4] == profile_bytes[..4])
        || profile.starts_with("AC55");

    if !is_valid {
        return Err(anyhow!("ERROR! Header unknown"));
    }

    let length_value = if profile != "HDR1" {
        // 3 bytes for length, 1 byte for randkey
        ((randkey as u32) << 24) | length
    } else {
        length
    };

    let mut header = Vec::with_capacity(8);
    header.extend_from_slice(&profile_bytes[..4]);
    header.extend_from_slice(&length_value.to_le_bytes());

    Ok(header)
}

fn print_info(header_info: &HeaderInfo, is_backup: bool) {
    println!("Profile: {}", header_info.profile);
    println!(
        "Body length: {} bytes ({:#x})\n",
        header_info.body_length, header_info.body_length
    );

    if header_info.profile == "HDR1" {
        println!("Plain text conf file\n");
    } else {
        println!("Obfuscated conf file");
        if let Some(randkey) = header_info.randkey {
            println!("Randkey: {} ({:#x})\n", randkey, randkey);
            if is_backup {
                warning_info_loss(randkey);
            }
        }
    }
}

fn warning_info_loss(randkey: u8) {
    if randkey > 4 && randkey < 14 {
        println!("Warning: Printable chars lost! Remake the backup.");
    }
    println!(
        "\nLost ASCII chars: {} ({:#x}), {} ({:#x}), {} ({:#x})",
        randkey,
        randkey,
        randkey + 1,
        randkey + 1,
        randkey + 2,
        randkey + 2
    );
    println!("\tIf you used one of these chars in your configs,");
    println!(
        "\tplease make the backup again until the randkey is higher or at least 3 value smaller."
    );
    println!("\tRecommended randkey values: randkey <= 4 (0x04) or randkey >= 14 (0x0E).");
    println!("\tBest is 0, only 2 chars lost (0x01 and 0x02).\n");
}

fn conf_to_json(body_data: &[u8], profile: &str) -> Result<JsonConfig> {
    let body_str = String::from_utf8_lossy(body_data);
    let string_array: Vec<&str> = body_str.split('\0').collect();

    let mut settings = BTreeMap::new();

    for string in string_array {
        if !string.is_empty() {
            if let Some((key, value)) = string.split_once('=') {
                settings.insert(key.to_string(), value.to_string());
            }
        }
    }

    Ok(JsonConfig {
        profile: profile.to_string(),
        settings,
    })
}

fn json_to_conf(json_config: &JsonConfig) -> Vec<u8> {
    let mut buff = Vec::new();

    for (key, value) in &json_config.settings {
        buff.extend_from_slice(key.as_bytes());
        buff.push(b'=');
        buff.extend_from_slice(value.as_bytes());
        buff.push(0x00);
    }

    // Align size to next KB
    let padding = 1024 - (buff.len() % 1024);
    if padding < 1024 {
        buff.extend(vec![0u8; padding]);
    }

    buff
}

fn conf_info(input_path: &PathBuf) -> Result<()> {
    println!("** Conf Info **");

    let mut file = File::open(input_path).context("Failed to open input file")?;
    let mut file_data = Vec::new();
    file.read_to_end(&mut file_data)?;

    let header_data = &file_data[..8];
    let header_info = parse_header(header_data)?;
    print_info(&header_info, true);

    Ok(())
}

fn conf_dump(input_path: &PathBuf, output_path: &PathBuf) -> Result<()> {
    println!("** Conf Dump **");

    let mut file = File::open(input_path).context("Failed to open input file")?;
    let mut file_data = Vec::new();
    file.read_to_end(&mut file_data)?;

    let header_data = &file_data[..8];
    let body_data = &file_data[8..];

    let header_info = parse_header(header_data)?;
    print_info(&header_info, true);

    let body_data = if header_info.profile != "HDR1" {
        deobfuscate_body(body_data, header_info.randkey.unwrap_or(0))
    } else {
        body_data.to_vec()
    };

    let json_config = conf_to_json(&body_data, &header_info.profile)?;

    let output_file = File::create(output_path).context("Failed to create output file")?;
    serde_json::to_writer_pretty(output_file, &json_config)?;

    println!("Configurations dumped successfully!");
    Ok(())
}

fn conf_pack(input_path: &PathBuf, output_path: &PathBuf, plaintext: bool) -> Result<()> {
    println!("** Conf Pack **");

    let file = File::open(input_path).context("Failed to open input file")?;
    let json_config: JsonConfig = serde_json::from_reader(file)
        .context("ERROR parsing dumped configurations file! Not json format")?;

    let mut profile = json_config.profile.clone();
    let mut randkey: u8 = 0;

    if plaintext {
        profile = "HDR1".to_string(); // force HDR1 profile if plaintext flag is set
    }

    let mut body_data = json_to_conf(&json_config);

    if profile != "HDR1" {
        randkey = 0; // static randkey 0 until asus/broadcom fixes the algorithm
        body_data = obfuscate_body(&body_data, randkey);
    }

    let header_data = create_header(body_data.len() as u32, &profile, randkey)?;
    let header_info = parse_header(&header_data)?;
    print_info(&header_info, false);

    let mut output_file = File::create(output_path).context("Failed to create output file")?;
    output_file.write_all(&header_data)?;
    output_file.write_all(&body_data)?;

    println!("Configurations packed successfully!");
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Info { input } => conf_info(&input)?,
        Commands::Dump { input, output } => conf_dump(&input, &output)?,
        Commands::Pack {
            input,
            output,
            plain,
        } => conf_pack(&input, &output, plain)?,
    }

    Ok(())
}
