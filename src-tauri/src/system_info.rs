use serde::Serialize;
use std::{
    fs,
    net::{IpAddr, UdpSocket},
    sync::Mutex,
};
use tauri::State;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemTelemetry {
    hostname: String,
    network: Option<String>,
    cpu_percent: u8,
    memory_percent: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct CpuTimes {
    idle: u64,
    total: u64,
}

pub struct SystemTelemetryState {
    previous_cpu: Mutex<CpuTimes>,
}

impl SystemTelemetryState {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            previous_cpu: Mutex::new(read_cpu_times()?),
        })
    }
}

#[tauri::command]
pub fn get_system_telemetry(
    state: State<'_, SystemTelemetryState>,
) -> Result<SystemTelemetry, String> {
    let current_cpu = read_cpu_times()?;
    let cpu_percent = {
        let mut previous_cpu = state
            .previous_cpu
            .lock()
            .map_err(|_| "CPU sampler lock is poisoned".to_string())?;
        let percent = cpu_usage_percent(*previous_cpu, current_cpu);
        *previous_cpu = current_cpu;
        percent
    };
    let memory = fs::read_to_string("/proc/meminfo")
        .map_err(|error| format!("could not read /proc/meminfo: {error}"))?;

    Ok(SystemTelemetry {
        hostname: read_hostname()?,
        network: local_network_address(),
        cpu_percent,
        memory_percent: memory_usage_percent(&memory)?,
    })
}

fn read_cpu_times() -> Result<CpuTimes, String> {
    let stat = fs::read_to_string("/proc/stat")
        .map_err(|error| format!("could not read /proc/stat: {error}"))?;
    parse_cpu_times(&stat)
}

fn parse_cpu_times(stat: &str) -> Result<CpuTimes, String> {
    let mut fields = stat
        .lines()
        .next()
        .ok_or_else(|| "/proc/stat is empty".to_string())?
        .split_whitespace();

    if fields.next() != Some("cpu") {
        return Err("/proc/stat has no aggregate CPU row".to_string());
    }

    let counters = fields
        .take(8)
        .map(|field| {
            field
                .parse::<u64>()
                .map_err(|error| format!("invalid CPU counter {field:?}: {error}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if counters.len() < 4 {
        return Err("aggregate CPU row has too few counters".to_string());
    }

    Ok(CpuTimes {
        idle: counters[3] + counters.get(4).copied().unwrap_or_default(),
        total: counters.iter().sum(),
    })
}

fn cpu_usage_percent(previous: CpuTimes, current: CpuTimes) -> u8 {
    let total = current.total.saturating_sub(previous.total);
    if total == 0 {
        return 0;
    }

    let idle = current.idle.saturating_sub(previous.idle).min(total);
    let busy = total - idle;
    ((busy * 100 + total / 2) / total).min(100) as u8
}

fn memory_usage_percent(meminfo: &str) -> Result<u8, String> {
    let total = meminfo_value(meminfo, "MemTotal")?;
    let available = meminfo_value(meminfo, "MemAvailable")?.min(total);
    if total == 0 {
        return Err("MemTotal is zero".to_string());
    }

    Ok((((total - available) * 100 + total / 2) / total).min(100) as u8)
}

fn meminfo_value(meminfo: &str, key: &str) -> Result<u64, String> {
    meminfo
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            (name == key).then(|| value.split_whitespace().next())?
        })
        .ok_or_else(|| format!("/proc/meminfo has no {key}"))?
        .parse::<u64>()
        .map_err(|error| format!("invalid {key} value: {error}"))
}

fn read_hostname() -> Result<String, String> {
    let hostname = fs::read_to_string("/etc/hostname")
        .map_err(|error| format!("could not read /etc/hostname: {error}"))?;
    let hostname = hostname.trim();

    if hostname.is_empty() {
        Err("hostname is empty".to_string())
    } else {
        Ok(hostname.to_string())
    }
}

fn local_network_address() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("1.1.1.1:80").ok()?;
    let address = socket.local_addr().ok()?.ip();

    match address {
        IpAddr::V4(address) if !address.is_loopback() && !address.is_unspecified() => {
            Some(address.to_string())
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_aggregate_cpu_counters_and_calculates_usage() {
        let previous = parse_cpu_times("cpu 100 0 50 850 0 0 0 0\n").unwrap();
        let current = parse_cpu_times("cpu 150 0 100 950 0 0 0 0\n").unwrap();

        assert_eq!(cpu_usage_percent(previous, current), 50);
    }

    #[test]
    fn calculates_used_memory_from_mem_available() {
        let memory = "MemTotal:        1000 kB\nMemAvailable:     250 kB\n";

        assert_eq!(memory_usage_percent(memory).unwrap(), 75);
    }

    #[test]
    fn serializes_only_the_frontend_contract() {
        let telemetry = SystemTelemetry {
            hostname: "archbox".to_string(),
            network: Some("10.0.2.15".to_string()),
            cpu_percent: 47,
            memory_percent: 63,
        };

        assert_eq!(
            serde_json::to_value(telemetry).unwrap(),
            serde_json::json!({
                "hostname": "archbox",
                "network": "10.0.2.15",
                "cpuPercent": 47,
                "memoryPercent": 63
            })
        );
    }
}
