use reqwest;
use serde::{Deserialize, Serialize};
use serde_json;
use std::env;
use std::fs::File;
use std::thread;
use std::time::Duration;
use tokio;

use std::fs::OpenOptions;
use std::io::Write;

#[derive(Serialize, Deserialize, Debug)]
struct HerpstatInfo {
    system: HerpstatSystemInfo,
    output1: HerpstatOutput,
    output2: HerpstatOutput,
}

impl HerpstatInfo {
    fn file_format(&self) -> String {
        format!(
            "{:?}, {:?}, {:?}",
            self.system.file_format(),
            self.output1.file_format(),
            self.output2.file_format(),
        )
    }
}

fn unwrap_or_null<T: ToString>(value: Option<T>) -> String {
    match value {
        Some(val) => val.to_string(),
        None => "null".into(),
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct HerpstatSystemInfo {
    nickname: String,
    mac: Option<String>,
    ip: Option<String>,
    firmware: f32,
    numberofoutputs: u8,
    powerresets: u32,
    internaltemp: f32,
    internaltempmax: f32,
    safetyrelay: String,
}
impl HerpstatSystemInfo {
    fn file_format(&self) -> String {
        format!("{:?}", self.nickname,)
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct HerpstatOutput {
    outputnickname: String,
    #[serde(rename = "probereadingTEMP")]
    probe_reading_temp: Option<f32>,
    currentsetting: Option<f32>,
    ramping: Option<String>,
    endoframpsetting: Option<f32>,
    #[serde(rename = "probereadingTEMPMAX")]
    probe_reading_temp_max: Option<f32>,
    #[serde(rename = "probereadingTEMPMIN")]
    probe_reading_temp_min: Option<f32>,
    #[serde(rename = "probereadingRH")]
    probe_reading_rh: Option<f32>,
    #[serde(rename = "probereadingRHMAX")]
    probe_reading_rh_max: Option<f32>,
    #[serde(rename = "probereadingRHMIN")]
    probe_reading_rh_min: Option<f32>,
    poweroutput: Option<f32>,
    #[serde(rename = "poweroutputLIMIT")]
    power_output_limit: Option<f32>,
    enablehighlowalarm: Option<i8>,
    highalarm: Option<f32>,
    lowalarm: Option<f32>,
    errorcode: Option<i32>,
    errorcodedescription: Option<String>,
}

impl HerpstatOutput {
    fn file_format(&self) -> String {
        format!(
            "{:?}, {:?}, {:?}, {:?}",
            self.outputnickname,
            unwrap_or_null(self.probe_reading_temp),
            unwrap_or_null(self.currentsetting),
            unwrap_or_null(self.poweroutput),
        )
    }
}

fn fetch_data_from_file() -> Result<HerpstatInfo, Box<dyn std::error::Error>> {
    let file = File::open("example-payload.json")?;
    let info: HerpstatInfo = serde_json::from_reader(file)?;

    Ok(info)
}

async fn fetch_data_from_web() -> Result<HerpstatInfo, Box<dyn std::error::Error>> {
    let url = "";
    let response = reqwest::get(url).await?.json::<HerpstatInfo>().await?;

    Ok(response)
}

// async fn fetch_data() -> Result<HerpstatInfo, Box<dyn std::error::Error>> {
//     if true {
//         let data = fetch_data_from_web().await?;
//         Ok(data)
//     } else {
//         let data = fetch_data_from_file();
//         Ok(data)
//     }
// }
//

fn append_to_file(data: &HerpstatInfo) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("herpstat_data.log")?;

    writeln!(file, "{:?}", data.file_format())?;

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // thread::sleep(Duration::from_secs(2)); // Pauses for 2 seconds
    let args: Vec<String> = env::args().collect();
    let url = &args[1];
    loop {
        // From website handling
        let data = reqwest::get(url).await?.json::<HerpstatInfo>().await?;

        // Print the deserialized struct
        println!("{:?}", data);
        append_to_file(&data);
        thread::sleep(Duration::from_secs(2));
    }
}
