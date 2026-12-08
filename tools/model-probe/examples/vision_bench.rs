//! Static real-image pipeline benchmark. Image decode/resize excluded.
use rusteyetrack_model_probe::Vision;
use std::{env,path::PathBuf,time::Instant};
fn main()->Result<(),Box<dyn std::error::Error>> {
    let env=ort::init_from(PathBuf::from(env::var("ORT_DLL")?))?.build()?;
    let models=PathBuf::from(env::var("MODEL_DIR")?);
    let fixture=PathBuf::from(env::var("FIXTURE_DIR")?).join("man_smiling.jpg");
    let original=image::open(fixture)?;
    for threads in [1,2] {
        let mut vision=Vision::new(&env,&models,threads)?;
        for (max_w,max_h) in [(640,480),(1280,720)] {
            let img=original.resize(max_w,max_h,image::imageops::FilterType::Triangle).to_rgb8();
            let (w,h)=(img.width() as usize,img.height() as usize);
            for force_detect in [true,false] {
                vision.reset();
                let mut times=Vec::with_capacity(100);
                let mut detect_count=0;
                for i in 0..115 {
                    if force_detect{vision.reset();}
                    let start=Instant::now();
                    let face=vision.track(img.as_raw(),w,h)?.ok_or("face lost during benchmark")?;
                    let ms=start.elapsed().as_secs_f64()*1000.;
                    if i>=15{times.push(ms);detect_count+=usize::from(face.detector_ran);}
                    std::hint::black_box(face);
                }
                times.sort_by(f64::total_cmp);
                println!("threads={threads} RGB={w}x{h} mode={} detections={detect_count}/100 p50_ms={:.3} p95_ms={:.3}",if force_detect{"detect+mesh"}else{"tracked ROI"},times[49],times[94]);
            }
        }
    }
    Ok(())
}
