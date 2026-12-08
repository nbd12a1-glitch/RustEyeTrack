//! Native ONNX CPU validation; synthetic input, not live tracking.
use ort::{environment::Environment, session::Session, value::TensorRef};
use std::{path::Path, time::Instant};

#[derive(Debug)]
pub struct Stats {
    pub output_counts: Vec<usize>,
    pub all_finite: bool,
    pub p50_ms: f64,
    pub p95_ms: f64,
}

pub fn probe(env: &Environment, model: &Path, side: usize, threads: usize, runs: usize)
    -> Result<Stats, Box<dyn std::error::Error>> {
    if ![128,256].contains(&side) || !(1..=2).contains(&threads) || !(1..=1000).contains(&runs) {
        return Err("unsupported probe parameters".into());
    }
    let mut session = Session::builder(env)?
        .with_intra_threads(threads).map_err(|e| e.to_string())?
        .with_inter_threads(1).map_err(|e| e.to_string())?
        .with_intra_op_spinning(false).map_err(|e| e.to_string())?
        .with_inter_op_spinning(false).map_err(|e| e.to_string())?
        .commit_from_file(model)?;
    if session.inputs().len()!=1 {return Err("expected one image input".into());}
    let data=vec![0.5f32;3*side*side];
    let shape=[1usize,3,side,side];
    let mut counts=Vec::new();
    let mut all_finite=true;
    let mut times=Vec::with_capacity(runs);
    for i in 0..(runs+15) {
        let input=TensorRef::from_array_view((shape,data.as_slice()))?;
        let start=Instant::now();
        let output=session.run(ort::inputs![input])?;
        let elapsed=start.elapsed().as_secs_f64()*1000.;
        if i>=15 {times.push(elapsed);}
        if i==0 {
            for (_,value) in output.iter() {
                let (_,v)=value.try_extract_tensor::<f32>()?;
                counts.push(v.len());
                all_finite &= v.iter().all(|x|x.is_finite());
            }
        } else {
            for (_,value) in output.iter() {
                let (_,v)=value.try_extract_tensor::<f32>()?;
                all_finite &= v.iter().all(|x|x.is_finite());
            }
        }
    }
    times.sort_by(f64::total_cmp);
    let percentile=|p:f64|times[((times.len() as f64*p).ceil() as usize).saturating_sub(1)];
    Ok(Stats{output_counts:counts,all_finite,p50_ms:percentile(0.5),p95_ms:percentile(0.95)})
}

mod vision;
pub use vision::{Face, Vision};
