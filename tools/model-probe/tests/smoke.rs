use std::{env, path::PathBuf};
use rusteyetrack_model_probe::probe;
#[test]
fn both_models_execute_and_match_output_contract() {
    let dll=PathBuf::from(env::var("ORT_DLL").expect("ORT_DLL"));
    let models=PathBuf::from(env::var("MODEL_DIR").expect("MODEL_DIR"));
    let env=ort::init_from(dll).unwrap().build().unwrap();
    for (name, side, counts) in [
        ("face_detection_short_range.onnx",128,vec![896,896*16]),
        ("face_landmarker_Nx3x256x256.onnx",256,vec![1,478*3]),
    ] {
        let stats=probe(&env,&models.join(name),side,1,3).unwrap();
        let mut actual=stats.output_counts.clone();actual.sort_unstable();
        let mut expected=counts;expected.sort_unstable();
        assert_eq!(actual,expected,"{name}");
        assert!(stats.all_finite);
        assert!(stats.p95_ms.is_finite() && stats.p95_ms>0.);
    }
}
