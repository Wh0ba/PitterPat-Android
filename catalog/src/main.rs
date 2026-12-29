use pitterpat_core::{animals::Species,pet::Pet,raster::{Canvas,Outline},wear::Accessory};
use std::{process::{Command,Stdio},io::Write};
const SIDE:i64=112;
fn main(){
    std::fs::create_dir_all("app/src/main/assets/portraits").unwrap();
    for (i,species) in Species::ALL.into_iter().enumerate() {
        if species.id() == "pig" {
            let _ = std::fs::remove_file(format!("app/src/main/assets/portraits/{i}.png"));
            continue;
        }
        let pet=Pet::new(species,0,Accessory::None,1);
        let mut canvas=Canvas::default();
        let mut scale=SIDE as f32;
        for _ in 0..3 {
            pet.draw_portrait(&mut canvas,scale,Outline::Sticker);
            let [x0,y0,x1,y1]=canvas.solid_bounds();
            let extent=(x1-x0).max(y1-y0);
            scale*= (SIDE-6) as f32 / extent as f32;
        }
        let [x0,y0,x1,y1]=canvas.solid_bounds().map(|v|v as i64);
        let (left,top)=((x0+x1-SIDE)/2,(y0+y1-SIDE)/2);
        let mut bytes=Vec::new();
        for y in top..top+SIDE {
            for x in left..left+SIDE {
                let pixel = if (0..canvas.width as i64).contains(&x) && (0..canvas.height as i64).contains(&y) {
                    canvas.pixels[y as usize*canvas.width+x as usize]
                } else {0};
                let [r,g,b,a]=pixel.to_le_bytes();
                let whole=|v:u8|(u32::from(v)*255/u32::from(a.max(1))).min(255) as u8;
                bytes.extend([whole(r),whole(g),whole(b),a]);
            }
        }
        let mut encoder=Command::new("convert").args(["-size",&format!("{SIDE}x{SIDE}"),"-depth","8","rgba:-","-strip",&format!("app/src/main/assets/portraits/{i}.png")]).stdin(Stdio::piped()).spawn().unwrap();
        encoder.stdin.take().unwrap().write_all(&bytes).unwrap();
        assert!(encoder.wait().unwrap().success());
    }
}
