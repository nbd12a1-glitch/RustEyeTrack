use std::{env,path::PathBuf};
use rusteyetrack_model_probe::probe;
fn main()->Result<(),Box<dyn std::error::Error>> {
    let dll=PathBuf::from(env::var("ORT_DLL")?);
    let models=PathBuf::from(env::var("MODEL_DIR")?);
    let env=ort::init_from(dll)?.build()?;
    println!("Synthetic constant tensor; 15 warmup + 100 timed runs per model/thread");
    for threads in [1,2] {
        for (name,side) in [("face_detection_short_range.onnx",128),("face_landmarker_Nx3x256x256.onnx",256)] {
            let s=probe(&env,&models.join(name),side,threads,100)?;
            println!("{name} threads={threads} counts={:?} finite={} p50_ms={:.3} p95_ms={:.3}",s.output_counts,s.all_finite,s.p50_ms,s.p95_ms);
            if !s.all_finite {return Err("nonfinite model output".into());}
        }
    }
    Ok(())
}
