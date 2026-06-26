//! base64-cli: Base64 encode/decode işlemleri yapan komut satırı aracı.
//! Algoritma RFC 4648 spesifikasyonuna göre sıfırdan implemente
//! edilmiştir, harici crate kullanılmaz.
//!
//! Kullanım:
//!     base64-cli encode "merhaba dünya"
//!     base64-cli decode "bWVyaGFiYSBkw7xueWE="
//!     base64-cli encode --file dosya.bin
//!     base64-cli decode --file kodlanmis.txt --output cikti.bin
//!     base64-cli encode --url-safe "veri"     # URL-safe alfabe (+ / yerine - _)
//!     echo "veri" | base64-cli encode --stdin

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::process;

const STANDARD_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_SAFE_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const PAD: u8 = b'=';

fn encode(data: &[u8], alphabet: &[u8], padding: bool) -> String {
    let mut result = Vec::with_capacity((data.len() + 2) / 3 * 4);

    for chunk in data.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);

        let n = (b0 as u32) << 16 | (b1 as u32) << 8 | (b2 as u32);

        result.push(alphabet[((n >> 18) & 0x3F) as usize]);
        result.push(alphabet[((n >> 12) & 0x3F) as usize]);

        if chunk.len() > 1 {
            result.push(alphabet[((n >> 6) & 0x3F) as usize]);
        } else if padding {
            result.push(PAD);
        }

        if chunk.len() > 2 {
            result.push(alphabet[(n & 0x3F) as usize]);
        } else if padding {
            result.push(PAD);
        }
    }

    String::from_utf8(result).expect("base64 çıktısı her zaman geçerli ASCII olmalı")
}

fn build_decode_table(alphabet: &[u8]) -> [i8; 256] {
    let mut table = [-1i8; 256];
    for (i, &c) in alphabet.iter().enumerate() {
        table[c as usize] = i as i8;
    }
    table
}

fn decode(input: &str, alphabet: &[u8]) -> Result<Vec<u8>, String> {
    let table = build_decode_table(alphabet);
    let cleaned: Vec<u8> = input
        .bytes()
        .filter(|&b| b != b'=' && !b.is_ascii_whitespace())
        .collect();

    let mut result = Vec::with_capacity(cleaned.len() / 4 * 3);

    for chunk in cleaned.chunks(4) {
        let mut values = [0u32; 4];
        for (i, &byte) in chunk.iter().enumerate() {
            let val = table[byte as usize];
            if val == -1 {
                return Err(format!("geçersiz base64 karakteri: '{}'", byte as char));
            }
            values[i] = val as u32;
        }

        let n = values[0] << 18 | values[1] << 12 | values[2] << 6 | values[3];

        result.push((n >> 16) as u8);
        if chunk.len() > 2 {
            result.push((n >> 8) as u8);
        }
        if chunk.len() > 3 {
            result.push(n as u8);
        }
    }

    Ok(result)
}

fn print_help() {
    println!("base64-cli — Base64 encode/decode aracı (RFC 4648, sıfırdan implementasyon)\n");
    println!("Kullanım:");
    println!("  base64-cli encode \"<metin>\"");
    println!("  base64-cli decode \"<base64>\"");
    println!("  base64-cli encode --file <dosya>");
    println!("  base64-cli decode --file <dosya> [--output <çıktı>]");
    println!("  base64-cli encode --stdin");
    println!("  echo \"veri\" | base64-cli encode --stdin\n");
    println!("Seçenekler:");
    println!("  --file <yol>      Dosyadan oku (metin argümanı yerine)");
    println!("  --stdin           Stdin'den oku");
    println!("  --output <yol>    Sonucu dosyaya yaz (verilmezse ekrana yazılır)");
    println!("  --url-safe        URL-safe alfabe kullan (+/  yerine -_)");
    println!("  --no-padding      Çıktıda '=' dolgu karakteri kullanma (encode için)");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        print_help();
        process::exit(0);
    }

    let command = &args[0];
    if command == "--help" || command == "-h" {
        print_help();
        return;
    }

    if command != "encode" && command != "decode" {
        eprintln!("Hata: Geçersiz komut '{}'. 'encode' veya 'decode' kullanın.", command);
        process::exit(1);
    }

    let mut use_stdin = false;
    let mut file_path: Option<String> = None;
    let mut output_path: Option<String> = None;
    let mut url_safe = false;
    let mut no_padding = false;
    let mut text_arg: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--stdin" => use_stdin = true,
            "--file" => {
                file_path = args.get(i + 1).cloned();
                i += 1;
            }
            "--output" => {
                output_path = args.get(i + 1).cloned();
                i += 1;
            }
            "--url-safe" => url_safe = true,
            "--no-padding" => no_padding = true,
            other => {
                if text_arg.is_none() {
                    text_arg = Some(other.to_string());
                }
            }
        }
        i += 1;
    }

    let alphabet = if url_safe { URL_SAFE_ALPHABET } else { STANDARD_ALPHABET };

    let input_bytes: Vec<u8> = if use_stdin {
        let mut buf = Vec::new();
        io::stdin().read_to_end(&mut buf).unwrap_or_else(|e| {
            eprintln!("Stdin okunamadı: {}", e);
            process::exit(1);
        });
        // Tek satırlık girdilerde sondaki yeni satırı temizle (encode için
        // beklenmeyen sonuçları önlemek amacıyla)
        if buf.last() == Some(&b'\n') {
            buf.pop();
        }
        buf
    } else if let Some(path) = &file_path {
        fs::read(path).unwrap_or_else(|e| {
            eprintln!("Hata: '{}' okunamadı: {}", path, e);
            process::exit(1);
        })
    } else if let Some(text) = &text_arg {
        text.clone().into_bytes()
    } else {
        eprintln!("Hata: Bir metin, --file veya --stdin belirtmelisiniz.");
        process::exit(1);
    };

    let output: Vec<u8> = if command == "encode" {
        let encoded = encode(&input_bytes, alphabet, !no_padding);
        encoded.into_bytes()
    } else {
        let text = String::from_utf8_lossy(&input_bytes);
        match decode(&text, alphabet) {
            Ok(decoded) => decoded,
            Err(e) => {
                eprintln!("Decode hatası: {}", e);
                process::exit(1);
            }
        }
    };

    if let Some(out_path) = output_path {
        fs::write(&out_path, &output).unwrap_or_else(|e| {
            eprintln!("Çıktı dosyası yazılamadı: {}", e);
            process::exit(1);
        });
        println!("Yazıldı: {} ({} byte)", out_path, output.len());
    } else {
        io::stdout().write_all(&output).unwrap();
        if command == "encode" {
            println!(); // encode çıktısı genellikle metin, sonuna yeni satır ekle
        }
    }
}
