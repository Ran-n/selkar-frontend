/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:32.607268
+ Revised: 	2026/12/24 16:05:16.735263
*/

//! Puts the Firebase project of `SELKAR_GOOGLE_SERVICES`, the path of its `google-services.json`, into the app. Nothing
//! in it is secret: every copy of an Android app carries it. Without it the app gets no pushes.

use std::error::Error;

use serde_json::{Value, json};

const FILE: &str = "SELKAR_GOOGLE_SERVICES";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-env-changed={FILE}");
    let path = std::env::var(FILE).unwrap_or_default();
    let project = if path.is_empty() {
        String::new()
    } else {
        println!("cargo::rerun-if-changed={path}");
        project(&serde_json::from_str(&std::fs::read_to_string(path)?)?).ok_or("it isn't a google-services.json")?
    };
    println!("cargo::rustc-env=SELKAR_FIREBASE={project}");
    Ok(())
}

fn project(file: &Value) -> Option<String> {
    let client = &file["client"][0];
    let options = json!({
        "project": file["project_info"]["project_id"].as_str()?,
        "sender": file["project_info"]["project_number"].as_str()?,
        "app": client["client_info"]["mobilesdk_app_id"].as_str()?,
        "key": client["api_key"][0]["current_key"].as_str()?,
    });
    Some(options.to_string())
}
