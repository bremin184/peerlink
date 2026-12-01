use peerlink_crypto_provider::PlatformSigningProvider;
use peerlink_windows_cng_poc::{WindowsSoftwareKsp, run_demo};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else {
        print_usage();
        return ExitCode::from(2);
    };
    let Some(alias) = args.next() else {
        print_usage();
        return ExitCode::from(2);
    };
    if args.next().is_some() {
        print_usage();
        return ExitCode::from(2);
    }

    match command.as_str() {
        "demo" => match run_demo(&alias) {
            Ok(evidence) => {
                println!("provider={}", evidence.provider);
                println!(
                    "key_action={}",
                    if evidence.key_was_created {
                        "created"
                    } else {
                        "opened"
                    }
                );
                println!("assurance={:?}", evidence.assurance);
                println!("exportability={:?}", evidence.exportability);
                println!("public_spki_bytes={}", evidence.spki_len);
                println!(
                    "rustls_cng_signature_verified={}",
                    evidence.signature_verified
                );
                println!(
                    "modified_message_rejected={}",
                    evidence.modified_message_rejected
                );
                println!(
                    "close_reopen_signing_verified={}",
                    evidence.reopened_key_verified
                );
                println!("key_persists_until_explicit_delete=true");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("PoC failed: {error}");
                ExitCode::FAILURE
            }
        },
        "delete" => match WindowsSoftwareKsp.delete(&alias) {
            Ok(()) => {
                println!("deleted=true");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("delete failed: {error}");
                ExitCode::FAILURE
            }
        },
        _ => {
            print_usage();
            ExitCode::from(2)
        }
    }
}

fn print_usage() {
    eprintln!("Usage: windows-cng-poc <demo|delete> <key-alias>");
    eprintln!("The alias is persisted by the Microsoft Software KSP until explicitly deleted.");
}
