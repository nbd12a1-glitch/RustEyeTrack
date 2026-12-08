use rusteyetrack_model_probe::Vision;
use std::{env,path::PathBuf};

#[test]
fn real_images_detect_mesh_and_reuse_roi_then_recover_from_loss() {
    let env=ort::init_from(PathBuf::from(env::var("ORT_DLL").unwrap())).unwrap().build().unwrap();
    let models=PathBuf::from(env::var("MODEL_DIR").unwrap());
    let fixtures=PathBuf::from(env::var("FIXTURE_DIR").unwrap());
    let mut vision=Vision::new(&env,&models,1).unwrap();
    assert!(vision.track(&[0;3],0,1).is_err());
    for file in ["man_smiling.jpg","woman.jpg"] {
        vision.reset();
        let img=image::open(fixtures.join(file)).unwrap().to_rgb8();
        let (w,h)=(img.width() as usize,img.height() as usize);
        let face=vision.track(img.as_raw(),w,h).unwrap().expect("fixture face detected");
        assert_eq!(face.points.len(),478);
        assert!(face.confidence>0.5);
        assert!(face.points.iter().flatten().all(|x|x.is_finite()));
        assert!(face.iris_horizontal.is_some(),"{file}");
        assert!(face.detector_ran);
        let face2=vision.track(img.as_raw(),w,h).unwrap().expect("repeat face tracked");
        assert!(!face2.detector_ran);
        let blank=vec![0;w*h*3];
        assert!(vision.track(&blank,w,h).unwrap().is_none());
        assert!(vision.track(&blank,w,h).unwrap().is_none());
        let face3=vision.track(img.as_raw(),w,h).unwrap().expect("face reacquired");
        assert!(face3.detector_ran);
    }
}
