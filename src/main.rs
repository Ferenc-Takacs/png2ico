use image::GenericImageView;
use std::fs::File;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let nev = if args.len() > 1 { &args[1] } else { "magnifier.png" };

    let img = image::open(&nev).expect( &(nev.to_owned() + " nem található") );
    let (width, height) = img.dimensions();
    if width > 256 || height > 256 {
        panic!("Az ikon mérete maximum 256x256 lehet!");
    }
    let rgba = img.to_rgba8();
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    let icon_image = ico::IconImage::from_rgba_data(width, height, rgba.into_raw());
    let entry = ico::IconDirEntry::encode(&icon_image).expect("Hiba az ikon kódolásakor");
    icon_dir.add_entry(entry);
    let outnev = nev.to_owned() + ".ico";
    // 5. Mentés
    let file = File::create(&outnev).expect( &(outnev.to_owned() + " fájl létrehozása sikertelen") );
    icon_dir.write(file).expect("Mentési hiba");
    
    println!("Az ICO fájl sikeresen elkészült: magnifier.ico");
}