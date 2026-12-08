use std::{io, net::{SocketAddr, UdpSocket}};

/// OpenTrack coordinates: x/y/z in cm, yaw/pitch/roll in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose([f64; 6]);
impl Pose {
    pub const ZERO: Self = Self([0.; 6]);
    pub fn new(values: [f64; 6]) -> Option<Self> {
        values.iter().all(|x| x.is_finite()).then_some(Self(values))
    }
    pub fn values(self) -> [f64; 6] { self.0 }
    pub fn packet(self) -> [u8; 48] {
        let mut bytes = [0; 48];
        for (chunk, value) in bytes.chunks_exact_mut(8).zip(self.0) {
            chunk.copy_from_slice(&value.to_le_bytes());
        }
        bytes
    }
}
/// Local UDP send only; success does not acknowledge receipt by OpenTrack.
pub fn send_pose(socket: &UdpSocket, to: SocketAddr, pose: Pose) -> io::Result<()> {
    if !to.ip().is_loopback() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "loopback only"));
    }
    let n = socket.send_to(&pose.packet(), to)?;
    if n != 48 { return Err(io::Error::new(io::ErrorKind::WriteZero, "partial pose packet")); }
    Ok(())
}
