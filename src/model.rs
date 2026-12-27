#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BinStats {
    pub bytes: u64,
    pub items: u64,
}

pub fn format_size(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = "B";
    for next in ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
        if value < 1024.0 { break; }
        value /= 1024.0;
        unit = next;
    }
    if unit == "B" { format!("{bytes} B") } else { format!("{value:.1} {unit}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_sizes() {
        assert_eq!(format_size(1 << 40), "1.0 TiB");
        assert_eq!(format_size(1 << 50), "1.0 PiB");
        assert_eq!(format_size(1 << 60), "1.0 EiB");
        assert_eq!(format_size(u64::MAX), "16.0 EiB");
    }
    #[test]
    fn sizes() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1.0 KiB");
        assert_eq!(format_size(1536), "1.5 KiB");
    }
}
