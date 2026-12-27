enum DiskType {
    SSD,
    HDD,
}
#[derive(Debug)]

enum DiskSize {
    KB(u32),
    MB(u32),
    GB(u32),
}

fn main() {
    let disk_type = DiskType::SSD;

    // error
    // if disk_type == DiskType::SSD {
    //     println!("Disk is SSD");
    // } else {
    //     println!("Disk is HDD");
    // }
    match disk_type {
        DiskType::SSD => println!("Disk is SSD"),
        DiskType::HDD => println!("Disk is HDD"),
    }
    let disk_size = DiskSize::GB(120);
    println!("{:?}", disk_size);
}