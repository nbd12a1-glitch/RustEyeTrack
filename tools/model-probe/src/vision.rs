//! Experimental single-face CPU pipeline for the approved ONNX models.
//! Tensor/anchor contracts follow the upstream Apache-2.0 model export documentation.
use ort::{environment::Environment, session::Session, value::TensorRef};
use std::path::Path;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const N:usize=478;
#[derive(Debug,Clone,Copy)]
struct Roi {cx:f32,cy:f32,side:f32,angle:f32}
impl Roi {
    fn map(self,x:f32,y:f32,n:f32)->[f32;2]{
        let (s,c)=self.angle.sin_cos();
        let dx=(x-n/2.)*self.side/n;let dy=(y-n/2.)*self.side/n;
        [self.cx+c*dx-s*dy,self.cy+s*dx+c*dy]
    }
}
#[derive(Debug)]
pub struct Face {
    pub points:[[f32;3];N],
    pub confidence:f32,
    pub iris_horizontal:Option<f32>,
    pub detector_ran:bool,
}
pub struct Vision {
    detector:Session, mesh:Session, anchors:[[f32;2];896],
    detect_input:Vec<f32>, mesh_input:Vec<f32>, roi:Option<Roi>,
    dimensions:Option<(usize,usize)>,
}
fn session(env:&Environment,p:&Path,threads:usize)->Result<Session>{
    Ok(Session::builder(env)?
        .with_intra_threads(threads).map_err(|e|e.to_string())?
        .with_inter_threads(1).map_err(|e|e.to_string())?
        .with_intra_op_spinning(false).map_err(|e|e.to_string())?
        .with_inter_op_spinning(false).map_err(|e|e.to_string())?
        .commit_from_file(p)?)
}
fn anchors()->[[f32;2];896]{
    let mut a=[[0.;2];896];let mut i=0;
    for (cells,repeats) in [(16,2),(8,6)] {
        for y in 0..cells {for x in 0..cells {for _ in 0..repeats {
            a[i]=[(x as f32+0.5)*128./cells as f32,(y as f32+0.5)*128./cells as f32];i+=1;
        }}}
    }
    a
}
fn sigmoid(x:f32)->f32{1./(1.+(-x.clamp(-80.,80.)).exp())}
fn pixel(rgb:&[u8],w:usize,h:usize,x:f32,y:f32)->[f32;3] {
    let x0=x.floor() as i32;let y0=y.floor() as i32;
    let a=x-x.floor();let b=y-y.floor();
    let mut out=[0.;3];
    for (xx,wx) in [(x0,1.-a),(x0+1,a)] {for (yy,wy) in [(y0,1.-b),(y0+1,b)] {
        if xx>=0&&yy>=0&&(xx as usize)<w&&(yy as usize)<h {
            let offset=(yy as usize*w+xx as usize)*3;
            for c in 0..3 {out[c]+=rgb[offset+c] as f32*wx*wy;}
        }
    }}
    out
}
fn tensor(rgb:&[u8],w:usize,h:usize,roi:Roi,n:usize,detector:bool,out:&mut [f32]){
    let plane=n*n;
    for y in 0..n {for x in 0..n {
        let [u,v]=roi.map(x as f32,y as f32,n as f32);
        let p=pixel(rgb,w,h,u,v);
        for c in 0..3{out[c*plane+y*n+x]=if detector {p[c]/127.5-1.}else{p[c]/255.};}
    }}
}
#[derive(Clone,Copy)]
struct Candidate{score:f32, v:[f32;16]}
fn candidate(row:&[f32],logit:f32,anchor:[f32;2])->Option<Candidate>{
    if !logit.is_finite()||!row.iter().all(|x|x.is_finite())||logit<0.||row[2]<=0.||row[3]<=0.{return None;}
    let mut v:[f32;16]=row.try_into().ok()?;
    v[0]+=anchor[0];v[1]+=anchor[1];
    for k in 0..6{v[4+2*k]+=anchor[0];v[5+2*k]+=anchor[1];}
    Some(Candidate{score:sigmoid(logit),v})
}
fn iou(a:&Candidate,b:&Candidate)->f32{
    let [ax,ay,aw,ah]=[a.v[0],a.v[1],a.v[2],a.v[3]];
    let [bx,by,bw,bh]=[b.v[0],b.v[1],b.v[2],b.v[3]];
    let w=((ax+aw/2.).min(bx+bw/2.)-(ax-aw/2.).max(bx-bw/2.)).max(0.);
    let h=((ay+ah/2.).min(by+bh/2.)-(ay-ah/2.).max(by-bh/2.)).max(0.);
    let inter=w*h;inter/(aw*ah+bw*bh-inter).max(1e-6)
}
fn best_roi(reg:&[f32],logits:&[f32],a:&[[f32;2];896],full:Roi)->Option<Roi>{
    let candidates=|| reg.chunks_exact(16).zip(logits).zip(a).filter_map(|((r,&l),&anchor)|candidate(r,l,anchor));
    let top=candidates().max_by(|a,b|a.score.total_cmp(&b.score))?;
    let mut v=[0.;16];let mut sum=0.;
    for c in candidates().filter(|c|iou(c,&top)>0.3){
        sum+=c.score;for (dst,src) in v.iter_mut().zip(c.v){*dst+=src*c.score;}
    }
    if sum<=0.{return None;}for x in &mut v{*x/=sum;}
    let [cx,cy]=full.map(v[0],v[1],128.);
    let side=v[2].max(v[3])*1.5*full.side/128.;
    let angle=(v[7]-v[5]).atan2(v[6]-v[4]);
    (side.is_finite()&&side>=8.&&side<=full.side*3.).then_some(Roi{cx,cy,side,angle})
}
fn mesh_roi(p:&[[f32;3];N],previous:Roi)->Roi{
    let mut min=[f32::INFINITY;2];let mut max=[f32::NEG_INFINITY;2];
    for pt in &p[..468]{for i in 0..2{min[i]=min[i].min(pt[i]);max[i]=max[i].max(pt[i]);}}
    let target=(max[0]-min[0]).max(max[1]-min[1])*1.5;
    let [a,b]=[p[33],p[263]];
    Roi{cx:(min[0]+max[0])/2.,cy:(min[1]+max[1])/2.,side:target.clamp(previous.side*0.7,previous.side*1.4),angle:(b[1]-a[1]).atan2(b[0]-a[0])}
}
fn eye_ratio(p:&[[f32;3];N],left:usize,right:usize,iris:usize)->Option<f32>{
    let (a,b,c)=(p[left],p[right],p[iris]);let dx=b[0]-a[0];let dy=b[1]-a[1];
    let norm=dx*dx+dy*dy;if norm<4.{return None;}
    let r=((c[0]-a[0])*dx+(c[1]-a[1])*dy)/norm;
    (r.is_finite()&&(-0.2..=1.2).contains(&r)).then_some(r.clamp(0.,1.))
}
impl Vision{
    pub fn new(env:&Environment,model_dir:&Path,threads:usize)->Result<Self>{
        if !(1..=2).contains(&threads){return Err("threads must be 1 or 2".into());}
        Ok(Self{detector:session(env,&model_dir.join("face_detection_short_range.onnx"),threads)?,
            mesh:session(env,&model_dir.join("face_landmarker_Nx3x256x256.onnx"),threads)?,
            anchors:anchors(),detect_input:vec![0.;3*128*128],mesh_input:vec![0.;3*256*256],roi:None,dimensions:None})
    }
    pub fn reset(&mut self){self.roi=None;self.dimensions=None;}
    /// RGB8, tightly packed row-major pixels. Returns None for absent/invalid face.
    pub fn track(&mut self,rgb:&[u8],w:usize,h:usize)->Result<Option<Face>>{
        if w==0||h==0||w>8192||h>8192||w.checked_mul(h).and_then(|n|n.checked_mul(3))!=Some(rgb.len()){
            return Err("invalid RGB frame".into());
        }
        if self.dimensions!=Some((w,h)){self.roi=None;self.dimensions=Some((w,h));}
        let detector_ran=self.roi.is_none();
        let roi=if let Some(r)=self.roi{r}else{
            let full=Roi{cx:w as f32/2.,cy:h as f32/2.,side:w.max(h) as f32,angle:0.};
            tensor(rgb,w,h,full,128,true,&mut self.detect_input);
            let input=TensorRef::from_array_view(([1usize,3,128,128],self.detect_input.as_slice()))?;
            let outputs=self.detector.run(ort::inputs![input])?;
            let (_,reg)=outputs.get("regressors").ok_or("missing regressors")?.try_extract_tensor::<f32>()?;
            let (_,logits)=outputs.get("scores").ok_or("missing scores")?.try_extract_tensor::<f32>()?;
            if reg.len()!=896*16||logits.len()!=896{return Err("unexpected detector output shape".into());}
            let Some(r)=best_roi(reg,logits,&self.anchors,full)else{return Ok(None)};r
        };
        tensor(rgb,w,h,roi,256,false,&mut self.mesh_input);
        let input=TensorRef::from_array_view(([1usize,3,256,256],self.mesh_input.as_slice()))?;
        let outputs=self.mesh.run(ort::inputs![input])?;
        let (_,raw)=outputs.get("landmarks").ok_or("missing landmarks")?.try_extract_tensor::<f32>()?;
        let (_,score)=outputs.get("score").ok_or("missing presence score")?.try_extract_tensor::<f32>()?;
        if raw.len()!=N*3||score.len()!=1{return Err("unexpected mesh output shape".into());}
        if !score[0].is_finite()||score[0]<0.||!raw.iter().all(|x|x.is_finite()){self.roi=None;return Ok(None);}
        let mut points=[[0.;3];N];
        for (dst,src) in points.iter_mut().zip(raw.chunks_exact(3)){
            let [x,y]=roi.map(src[0],src[1],256.);*dst=[x,y,src[2]*roi.side/256.];
        }
        self.roi=Some(mesh_roi(&points,roi));
        let iris_horizontal=eye_ratio(&points,33,133,468).zip(eye_ratio(&points,362,263,473)).map(|(a,b)|(a+b)/2.);
        Ok(Some(Face{points,confidence:sigmoid(score[0]),iris_horizontal,detector_ran}))
    }
}
