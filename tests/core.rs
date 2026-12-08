use rusteyetrack::{Pose, Engine, Sample, Latest, send_pose, OneEuro};
use std::net::UdpSocket;
use std::time::Duration;
fn pose(v: [f64;6]) -> Pose { Pose::new(v).unwrap() }
fn ms(t:u64)->Duration {Duration::from_millis(t)}
fn sample(t:u64,yaw:f64,gaze:Option<f64>)->Sample {
    Sample{at:ms(t),head:pose([0.,0.,0.,yaw,0.,0.]),gaze_yaw:gaze}
}
#[test] fn packet_is_six_little_endian_doubles() {
    let values=[1.25,-2.5,3.75,40.,-15.,5.];
    let b=pose(values).packet();
    assert_eq!(b.len(),48);
    for (i,v) in values.iter().enumerate(){assert_eq!(&b[i*8..i*8+8], &v.to_le_bytes());}
}
#[test] fn pose_rejects_nonfinite() {
    for v in [f64::NAN,f64::INFINITY,f64::NEG_INFINITY] {assert!(Pose::new([0.,0.,v,0.,0.,0.]).is_none());}
}
#[test] fn udp_loopback_receives_exact_packet() {
    let rx=UdpSocket::bind("127.0.0.1:0").unwrap();
    rx.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    let tx=UdpSocket::bind("127.0.0.1:0").unwrap();
    let p=pose([1.,2.,3.,4.,5.,6.]);
    send_pose(&tx,rx.local_addr().unwrap(),p).unwrap();
    let mut buf=[0u8;64]; let n=rx.recv(&mut buf).unwrap();
    assert_eq!(&buf[..n],&p.packet());
}
#[test] fn mailbox_overwrites_instead_of_queueing() {
    let m=Latest::default(); m.publish(1); m.publish(2); m.publish(3);
    assert_eq!(m.take(),Some(3));assert_eq!(m.take(),None);
}
#[test] fn first_sample_sets_neutral_and_recenter_works() {
    let mut e=Engine::default();e.ingest(sample(0,10.,None));assert_eq!(e.output(ms(0)),Pose::ZERO);
    e.ingest(sample(50,20.,None));assert!(e.output(ms(50)).values()[3]>0.);
    e.recenter();assert_eq!(e.output(ms(50)),Pose::ZERO);
}
#[test] fn stale_pose_fades_to_neutral() {
    let mut e=Engine::default();e.ingest(sample(0,0.,None));e.ingest(sample(50,20.,None));
    assert!(e.output(ms(150)).values()[3]>0.);
    let partial=e.output(ms(350)).values()[3];
    assert!(partial>0. && partial<50.);
    assert_eq!(e.output(ms(1000)),Pose::ZERO);
}
#[test] fn invalid_gaze_never_corrupts_head_pose() {
    let mut e=Engine::default();e.ingest(sample(0,0.,None));e.ingest(sample(50,10.,Some(f64::NAN)));
    let p=e.output(ms(50));assert_eq!(p.values()[3],25.);assert_eq!(p.values()[4],0.);
}
#[test] fn gaze_is_disabled_until_calibrated_and_only_horizontal() {
    let mut e=Engine::default();e.ingest(sample(0,0.,None));e.ingest(sample(50,0.,Some(20.)));
    assert_eq!(e.output(ms(50)),Pose::ZERO);e.set_gaze_enabled(true);e.ingest(sample(100,0.,Some(20.)));
    let p=e.output(ms(100)).values();assert!(p[3]>0. && p[3]<=10.);assert_eq!(p[4],0.);
}
#[test] fn invalid_eyes_remove_gaze_and_keep_head() {
    let mut e=Engine::default();e.set_gaze_enabled(true);e.ingest(sample(0,0.,None));
    e.ingest(sample(50,0.,Some(20.)));assert!(e.output(ms(50)).values()[3]>0.);
    e.ingest(sample(100,10.,None));assert_eq!(e.output(ms(100)).values()[3],25.);
}
#[test] fn pause_and_resume_wait_for_new_sample() {
    let mut e=Engine::default();e.ingest(sample(0,0.,None));e.ingest(sample(50,20.,None));e.set_paused(true);
    assert_eq!(e.output(ms(50)),Pose::ZERO);e.set_paused(false);assert_eq!(e.output(ms(50)),Pose::ZERO);
    e.ingest(sample(100,20.,None));assert_eq!(e.output(ms(100)),Pose::ZERO);
}
#[test] fn out_of_order_sample_is_ignored() {
    let mut e=Engine::default();e.ingest(sample(0,0.,None));e.ingest(sample(100,10.,None));e.ingest(sample(50,-90.,None));
    assert_eq!(e.output(ms(100)).values()[3],25.);
}
#[test] fn one_euro_reduces_small_step_and_handles_duplicate_time() {
    let mut f=OneEuro::new(1.,0.1).unwrap();assert_eq!(f.update(0.,ms(0)),Some(0.));
    let x=f.update(1.,ms(50)).unwrap();assert!(x>0.&&x<1.);
    assert_eq!(f.update(100.,ms(50)),Some(x));assert_eq!(f.update(f64::NAN,ms(100)),None);
}
