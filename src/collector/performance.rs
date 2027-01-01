use serde::Serialize;
use sysinfo::System;

#[derive(Debug, Serialize)]
pub struct Performance {
    pub cpu_percentage: f32,
    pub mem_used: u64,
    pub mem_total: u64,
}

pub fn performance_metrics(sys: &System) -> Performance {
    Performance {
        cpu_percentage: sys.global_cpu_usage(),
        mem_used: sys.used_memory(),
        mem_total: sys.total_memory(),
    }
}
