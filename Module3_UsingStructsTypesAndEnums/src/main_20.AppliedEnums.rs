enum FileSize {
    B(u64),
    KB(u64),
    MB(u64),
    GB(u64),
}

impl FileSize {
    fn format_size(&self) -> String {
        match self {
            FileSize::B(b) => format!("{} B", b),
            FileSize::KB(kb) => format!("{:.2} KB", kb),
            FileSize::MB(mb) => format!("{:.2} MB", mb),
            FileSize::GB(gb) => format!("{:.2} GB", gb),
        }
    }
}
fn main() {
    let size = 1_000_000_000;
    let filesize = match size {
        0..=999 => FileSize::B(size),
        1000..=999_999 => FileSize::KB(size / 1000),
        1000000..=999_999_999 => FileSize::MB(size / 1000000),
        _ => FileSize::GB(size / 1000000000),
    };
    println!("File size: {}", filesize.format_size());
}