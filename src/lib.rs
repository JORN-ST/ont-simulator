pub mod model;

use reqwest::{Url, blocking::Client, redirect::Policy};
use serde_json::{Value, json};
use std::{collections::BTreeMap, error::Error, io::Read, time::Duration};

pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
const MAX_REPLY: u64 = 1 << 20;
pub const DEFAULT_SERIAL: &str = "000001-ONT-000000000001";

pub fn parse_serial(serial: &str) -> Result<(&str, &str, &str)> {
    let mut fields = serial.split('-');
    let (Some(oui), Some(class), Some(sn), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err("serial must have OUI-ProductClass-SerialNumber form".into());
    };
    let hex = |s: &str| {
        s.bytes()
            .all(|c| c.is_ascii_digit() || (b'A'..=b'F').contains(&c))
    };
    if oui.len() != 6
        || sn.len() != 12
        || !hex(oui)
        || !hex(sn)
        || class.is_empty()
        || !class.bytes().all(|c| c.is_ascii_alphanumeric())
        || serial.len() > 63
    {
        return Err("invalid serial (6 uppercase hex OUI, alphanumeric product class, 12 uppercase hex serial)".into());
    }
    Ok((oui, class, sn))
}

fn hash(path: &str, seed: u64) -> u64 {
    path.bytes().fold(0xcbf29ce484222325 ^ seed, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

fn pseudo_value(path: &str, serial: &str, seed: u64) -> String {
    let n = hash(path, seed);
    if path.ends_with("SerialNumber") {
        return serial.rsplit('-').next().unwrap_or(serial).into();
    }
    if path.ends_with("Manufacturer") {
        return "libtrModern".into();
    }
    if path.ends_with("ModelName") {
        return "ONT-SIM".into();
    }
    if path.ends_with("Enable") {
        return n.is_multiple_of(2).to_string();
    }
    if path.ends_with("IPAddress") {
        return format!("192.0.2.{}", 1 + n % 250);
    }
    if path.ends_with("MACAddress") {
        return format!(
            "02:00:00:{:02X}:{:02X}:{:02X}",
            (n >> 16) & 255,
            (n >> 8) & 255,
            n & 255
        );
    }
    if path.contains("Temperature") {
        return (35 + n % 30).to_string();
    }
    if path.contains("RSSI") || path.contains("Signal") {
        return (-28 + (n % 12) as i32).to_string();
    }
    if ["Count", "Errors", "Packets", "Bytes", "Uptime"]
        .iter()
        .any(|key| path.contains(key))
    {
        return (n % 1000000).to_string();
    }
    if path.contains("VLAN") {
        return (1 + n % 4094).to_string();
    }
    format!("value-{}", n % 10000)
}

pub fn model_payload(serial: &str, seed: u64) -> Result<Value> {
    parse_serial(serial)?;
    let paths = model::parameter_paths()?;
    let values: BTreeMap<_, _> = paths
        .into_iter()
        .map(|p| (p, pseudo_value(p, serial, seed)))
        .collect();
    if values.len() != model::PARAM_COUNT {
        return Err("duplicate model paths".into());
    }
    Ok(json!({"device": serial, "values": values}))
}

pub fn inform_payload(serial: &str) -> Result<String> {
    let (oui, class, sn) = parse_serial(serial)?;
    // All interpolated fields are restricted to ASCII alphanumerics and '-'.
    Ok(format!(
        "<soap:Envelope xmlns:soap=\"http://schemas.xmlsoap.org/soap/envelope/\" xmlns:cwmp=\"urn:dslforum-org:cwmp-1-2\"><soap:Header><cwmp:ID>{serial}</cwmp:ID></soap:Header><soap:Body><cwmp:Inform><DeviceId><Manufacturer>libtrModern</Manufacturer><OUI>{oui}</OUI><ProductClass>{class}</ProductClass><SerialNumber>{sn}</SerialNumber></DeviceId></cwmp:Inform></soap:Body></soap:Envelope>"
    ))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FaultMode {
    #[default]
    None,
    Truncated,
    NoSerial,
    Garbage,
    Fault9005,
}

impl FaultMode {
    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "none" => Self::None,
            "truncated" => Self::Truncated,
            "no-serial" => Self::NoSerial,
            "garbage" => Self::Garbage,
            "fault9005" => Self::Fault9005,
            _ => return Err(format!("unknown fault mode: {s}").into()),
        })
    }
    pub fn apply(&self, inform: String) -> String {
        match self {
            Self::None => inform,
            Self::Truncated => inform[..inform.len() / 2].to_string(),
            Self::NoSerial => inform.replace(
                &format!("<cwmp:ID>{}</cwmp:ID>", inform.split("<cwmp:ID>").nth(1).and_then(|t| t.split('<').next()).unwrap_or("")),
                "<cwmp:ID></cwmp:ID>",
            ),
            Self::Garbage => "not xml at all".to_string(),
            Self::Fault9005 => inform.replace(
                "<cwmp:Inform>",
                "<cwmp:Fault><FaultCode>9005</FaultCode><FaultString>Invalid parameter name</FaultString></cwmp:Fault><cwmp:Inform>",
            ),
        }
    }
}

pub struct Simulator {
    client: Client,
    base: Url,
    serial: String,
    seed: u64,
    cycles: u64,
    fec_errors: u64,
    pub fault: FaultMode,
}

impl Simulator {
    pub fn new(host: &str, port: u16, serial: &str, seed: u64, timeout: Duration) -> Result<Self> {
        parse_serial(serial)?;
        if port == 0 || timeout.is_zero() {
            return Err("port and timeout must be nonzero".into());
        }
        let mut base = Url::parse("http://127.0.0.1/")?;
        base.set_host(Some(host)).map_err(|_| "invalid ACS host")?;
        base.set_port(Some(port)).map_err(|_| "invalid ACS port")?;
        let client = Client::builder()
            .connect_timeout(timeout)
            .timeout(timeout)
            .redirect(Policy::none())
            .no_proxy()
            .build()?;
        Ok(Self {
            client,
            base,
            serial: serial.into(),
            seed,
            cycles: 0,
            fec_errors: 0,
            fault: FaultMode::None,
        })
    }
    pub fn with_tls(mut self, insecure: bool) -> Result<Self> {
        let mut base = self.base.clone();
        base.set_scheme("https").map_err(|_| "tls scheme")?;
        self.base = base;
        self.client = Client::builder()
            .danger_accept_invalid_certs(insecure)
            .redirect(Policy::none())
            .no_proxy()
            .build()?;
        Ok(self)
    }
    fn post(&self, path: &str, body: String, kind: &str) -> Result<Vec<u8>> {
        let response = self
            .client
            .post(self.base.join(path)?)
            .header("Content-Type", kind)
            .body(body)
            .send()?;
        if !response.status().is_success() {
            return Err(format!("{path}: HTTP {}", response.status()).into());
        }
        let mut bytes = Vec::new();
        response.take(MAX_REPLY + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_REPLY {
            return Err("ACS response exceeds 1 MiB".into());
        }
        Ok(bytes)
    }
    /// Answer a queued ACS RPC (Get/Set/Reboot/Download) or validate
    /// a plain InformResponse.
    fn handle_acs_reply(&self, reply: &[u8]) -> Result<()> {
        let text = String::from_utf8_lossy(reply);
        let respond = |body: String| -> Result<()> {
            self.post("/cwmp", body, "text/xml; charset=utf-8")?;
            Ok(())
        };
        let envelope = |inner: &str| {
            format!(
                "<soap:Envelope xmlns:soap=\"http://schemas.xmlsoap.org/soap/envelope/\" xmlns:cwmp=\"urn:dslforum-org:cwmp-1-2\"><soap:Header><cwmp:ID>{}</cwmp:ID></soap:Header><soap:Body>{inner}</soap:Body></soap:Envelope>",
                self.serial
            )
        };
        if text.contains("<cwmp:GetParameterValues>") {
            let mut items = String::new();
            for name in text.split("<string>").skip(1) {
                if let Some(n) = name.split("</string>").next() {
                    items += &format!(
                        "<ParameterValueStruct><Name>{n}</Name><Value>{}</Value></ParameterValueStruct>",
                        pseudo_value(n, &self.serial, self.seed)
                    );
                }
            }
            return respond(envelope(&format!(
                "<cwmp:GetParameterValuesResponse><ParameterList>{items}</ParameterList></cwmp:GetParameterValuesResponse>"
            )));
        }
        if text.contains("<cwmp:SetParameterValues>") {
            return respond(envelope(
                "<cwmp:SetParameterValuesResponse><Status>0</Status></cwmp:SetParameterValuesResponse>",
            ));
        }
        if text.contains("<cwmp:Reboot>") || text.contains("<cwmp:Download>") {
            return respond(envelope(
                "<cwmp:TransferComplete><CommandKey>modern-acs</CommandKey><FaultStruct><FaultCode>0</FaultCode><FaultString/></FaultStruct></cwmp:TransferComplete>",
            ));
        }
        Ok(model::verify_inform_response(reply, &self.serial)?)
    }
    pub fn publish_model(&self) -> Result<usize> {
        let payload = model_payload(&self.serial, self.seed)?;
        self.post("/api/model-values", payload.to_string(), "application/json")?;
        Ok(model::PARAM_COUNT)
    }
    pub fn cycle(&mut self, uptime: u64) -> Result<Value> {
        let reply = self.post(
            "/cwmp",
            self.fault.apply(inform_payload(&self.serial)?),
            "text/xml; charset=utf-8",
        )?;
        self.handle_acs_reply(&reply)?;
        let n = hash(&self.serial, self.seed ^ self.cycles);
        self.cycles = self.cycles.saturating_add(1);
        self.fec_errors = self.fec_errors.saturating_add(n % 4);
        let telemetry = json!({"device": self.serial, "rssi_dbm": -26.0 + (n % 61) as f64/10.0,
            "tx_dbm": 2.0 + ((n>>8)%11) as f64/10.0, "temp_c": 45.0 + ((n>>16)%101) as f64/10.0,
            "uptime_s": uptime, "fec_errors": self.fec_errors});
        self.post("/api/telemetry", telemetry.to_string(), "application/json")?;
        Ok(telemetry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_uses_c_paths_and_seed() {
        let p = model_payload(DEFAULT_SERIAL, 42).unwrap();
        assert_eq!(p["values"].as_object().unwrap().len(), model::PARAM_COUNT);
        assert_eq!(p, model_payload(DEFAULT_SERIAL, 42).unwrap());
        assert_eq!(
            p["values"]["Device.DeviceInfo.SerialNumber"],
            "000000000001"
        );
        assert_ne!(p, model_payload(DEFAULT_SERIAL, 43).unwrap());
    }
    #[test]
    fn fault_modes_transform_inform() {
        let inform = inform_payload(DEFAULT_SERIAL).unwrap();
        assert_eq!(FaultMode::None.apply(inform.clone()), inform);
        assert!(FaultMode::Truncated.apply(inform.clone()).len() < inform.len());
        assert!(
            FaultMode::NoSerial
                .apply(inform.clone())
                .contains("<cwmp:ID></cwmp:ID>")
        );
        assert_eq!(FaultMode::Garbage.apply(inform.clone()), "not xml at all");
        assert!(FaultMode::Fault9005.apply(inform).contains("9005"));
        assert!(FaultMode::parse("bogus").is_err());
    }
    #[test]
    fn serial_validation_prevents_data_injection() {
        assert!(parse_serial(DEFAULT_SERIAL).is_ok());
        assert!(parse_serial("bad").is_err());
        assert!(parse_serial("000001-<bad>-000000000001").is_err());
        assert!(
            inform_payload(DEFAULT_SERIAL)
                .unwrap()
                .contains("<OUI>000001</OUI>")
        );
    }
}
