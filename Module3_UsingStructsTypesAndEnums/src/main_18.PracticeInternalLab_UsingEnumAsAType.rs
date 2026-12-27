#[derive(Debug)]
enum WineRegions {
    Bordeaux,
    Burgundy,
    Champagne,
    Tuscany,
    Rioja,
    NapaValley,
    Australia,
}

struct Wine {
    name: String,
    region: WineRegions,
}

fn supported_regions(w: WineRegions) {
    match w {
        WineRegions::Rioja => println!("Rioja is supported!"),
        _ => println!("{w:?} is not supported"),
    }
}

#[derive(Debug)]
enum Popularity {
    VeryPopular,
    Popular,
    Average,
    NotPopular,
} 
fn popularity(w: &WineRegions) -> Popularity {
    match w {
        WineRegions::Australia => Popularity::Popular,
        WineRegions::Bordeaux => Popularity::VeryPopular,
        WineRegions::Burgundy => Popularity::NotPopular,
        WineRegions::Champagne => Popularity::VeryPopular,
        WineRegions::NapaValley => Popularity::NotPopular,
        WineRegions::Rioja => Popularity::Popular,
        WineRegions::Tuscany => Popularity::Popular,
    }
}
fn main() {
    let wine1 = Wine {
        name: String::from("Chateau Margaux"),
        region: WineRegions::Bordeaux,
    };
    let wine2 = Wine {
        name: String::from("Barolo"),
        region: WineRegions::Tuscany,
    };
    let wine3 = Wine {
        name: String::from("Yellow Tail"),
        region: WineRegions::Australia,
    };
    println!("Wine 1: {} from {:?}", wine1.name, wine1.region);
    println!("Wine 2: {} from {:?}", wine2.name, wine2.region);
    println!("Wine 3: {} from {:?}", wine3.name, wine3.region);
    supported_regions(wine1.region);
    supported_regions(WineRegions::Rioja);

    for w in vec![WineRegions::Australia, WineRegions::Bordeaux] {
        println!("Popularity of {:?} is {:?}", w, popularity(&w));
    }
}