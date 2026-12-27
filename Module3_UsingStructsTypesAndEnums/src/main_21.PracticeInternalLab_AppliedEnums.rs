#[derive(Debug)]
enum FileSize {
    B(f64),
    KB(f64),
    MB(f64),
    GB(f64),
    TB(f64),
}

impl FileSize {
    fn format_size(&self) -> String {
        match self {
            FileSize::B(b) => format!("{} B", b),
            FileSize::KB(kb) => format!("{:.2} KB", kb),
            FileSize::MB(mb) => format!("{:.2} MB", mb),
            FileSize::GB(gb) => format!("{:.2} GB", gb),
            FileSize::TB(tb) => format!("{:.2} TB", tb),
        }
    }
    fn optimize_unit(&self) -> FileSize {
        // restore byte unit
        let base: f64 = 1024.0;
        let byte = match self {
            FileSize::B(b) => *b,
            FileSize::KB(kb) => *kb * base,
            FileSize::MB(mb) => *mb * base.powi(2),
            FileSize::GB(gb) => *gb * base.powi(3),
            FileSize::TB(tb) => *tb * base.powi(4),
        };
        return match byte {
            b if b < base => FileSize::B(b),
            b if b < base.powi(2) => FileSize::KB(b / base),
            b if b < base.powi(3) => FileSize::MB(b / base.powi(2)),
            b if b < base.powi(3) => FileSize::GB(b / base.powi(3)),
            b => FileSize::TB(b / base.powi(4)),
        };
    }
}
fn main() {
    let size: i64 = 1_543_654_000_000_000;
    let base = 1024;
    let base2 = base * base;
    let base3 = base2 * base;
    let base4 = base3 * base;
    let filesize = match size {
        size if size < base => FileSize::B(size as f64),
        size if size < base2 => FileSize::KB(size as f64 / base as f64),
        size if size < base3 => FileSize::MB(size as f64 / base2 as f64),
        size if size < base3 => FileSize::GB(size as f64 / base3 as f64),
        _ => FileSize::TB(size as f64 / base4 as f64),
    };
    println!("File size: {}", filesize.format_size());
    
    let s = FileSize::B(2500.0);
    println!("{:?}", s.optimize_unit().format_size());
}