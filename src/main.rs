use std::fs::File;
use std::io::Write;
use serde::{Serialize, Deserialize};
use ed25519_dalek::{Keypair, Signer};
use rand::rngs::OsRng;
use base64::{engine::general_purpose, Engine as _}; // ✅ modern base64 API

#[derive(Serialize, Deserialize, Debug)]
struct Certificate {
    device_id: String,
    owner: String,
    wipe_method: String,
    issued_at: String,
    issuer_public_key: String,
    issuer_signature: String,
}

fn generate_certificate(device_id: &str, owner: &str, wipe_method: &str, issued_at: &str, issuer: &str) -> Certificate {
    let mut csprng = OsRng;
    let keypair: Keypair = Keypair::generate(&mut csprng);

    // Content to sign
    let cert_content = format!("{}-{}-{}-{}-{}", device_id, owner, wipe_method, issued_at, issuer);

    // Sign the content
    let signature = keypair.sign(cert_content.as_bytes());

    Certificate {
        device_id: device_id.to_string(),
        owner: owner.to_string(),
        wipe_method: wipe_method.to_string(),
        issued_at: issued_at.to_string(),
        issuer_public_key: general_purpose::STANDARD.encode(keypair.public.to_bytes()), // ✅ fixed
        issuer_signature: general_purpose::STANDARD.encode(signature.to_bytes()),       // ✅ fixed
    }
}

fn save_certificate(cert: &Certificate, filename: &str) {
    let cert_json = serde_json::to_string_pretty(cert).unwrap();
    let mut file = File::create(filename).unwrap();
    file.write_all(cert_json.as_bytes()).unwrap();
}

fn main() {
    let cert = generate_certificate(
        "SN12345-XYZ",
        "Ramalingam",
        "DoD 5220.22-M",
        "2025-09-17T10:30:00Z",
        "Rajalakshmi Engineering College"
    );

    println!("Generated Certificate: {:?}", cert);

    save_certificate(&cert, "certificate.json");
    println!("Certificate saved to certificate.json");
}
