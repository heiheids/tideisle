//! 局域网帧协议。只负责有界、非阻塞的消息收发，房间与模拟均不依赖窗口。
use serde::{Serialize, de::DeserializeOwned};
use std::{
    io::{self, ErrorKind, Read, Write},
    net::TcpStream,
    time::{Duration, Instant},
};
// 13：扩展海域、遗迹坐标迁移、果树和独立装备重铸计数。
// v14：独立探索和标记、聊天室、Alt 组合输入及网格地形。
// v15：耕地、工业设备及其操作面板。
// v16：可命名标记、创造取物、灯具与分型库存。
// v17：四格种植盘与洞穴轮次。
// v18：大型地牢、机器活动、钓获事件。
// v19：按访客所在房间同步怪潮，小怪等级映射到三档属性。
// v20：同步远洋入口选址，避免旧客户端在错误岛屿进出地牢。
// 三种独立种子和农田待运种子，旧客户端无法正确显示。
// v22：个人销毁格、工作台箱子范围与传送石名称同步。
// v23：工作台搜索与动态排序后按原始配方序号请求制作。
// v25：500 堆叠、批量制作和拆解、挑战难度与新键位。
// v26：动物拴引与围栏归属、储存机过滤和新增工具状态。
pub const VERSION: u16 = 26;
pub const MAX_FRAME: usize = 4 * 1024 * 1024;
pub struct Wire {
    socket: TcpStream,
    rx: Vec<u8>,
    tx: Vec<u8>,
    sent: usize,
    last: Instant,
}
impl Wire {
    pub fn new(socket: TcpStream) -> io::Result<Self> {
        socket.set_nonblocking(true)?;
        socket.set_nodelay(true)?;
        Ok(Self {
            socket,
            rx: vec![],
            tx: vec![],
            sent: 0,
            last: Instant::now(),
        })
    }
    // 单步模拟测试必须先确认输入帧已到达，否则测到的是 TCP 延迟而非松键行为。
    #[cfg(test)]
    pub(crate) fn wait_for_input_frame(&self) {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut bytes = [0u8; 2048 + 4];
        loop {
            match self.socket.peek(&mut bytes) {
                Ok(0) => panic!("连接提前关闭"),
                Ok(n) if n >= 4 => {
                    let header = u32::from_be_bytes(bytes[..4].try_into().unwrap());
                    if n >= 4 + (header & 0x7fff_ffff) as usize {
                        return;
                    }
                }
                Ok(_) => {}
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                Err(e) => panic!("读取输入失败: {e}"),
            }
            assert!(Instant::now() < deadline, "等待输入帧超时");
            std::thread::yield_now();
        }
    }
    pub fn idle(&self) -> bool {
        self.tx.is_empty()
    }
    pub fn flush(&mut self) -> io::Result<()> {
        while self.sent < self.tx.len() {
            match self.socket.write(&self.tx[self.sent..]) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(n) => self.sent += n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(()),
                Err(e) => return Err(e),
            }
        }
        self.tx.clear();
        self.sent = 0;
        Ok(())
    }
    pub fn send(&mut self, msg: &impl Serialize) -> io::Result<()> {
        let bytes = serde_json::to_vec(msg)?;
        if bytes.len() > MAX_FRAME || self.tx.len() + bytes.len() > 2 * MAX_FRAME {
            return Err(ErrorKind::InvalidData.into());
        }
        // 帧头最高位标记压缩。短操作包直接发，世界快照同时限制压缩前后的大小。
        let (bytes, flag) = if bytes.len() > 2048 {
            (miniz_oxide::deflate::compress_to_vec(&bytes, 1), 1u32 << 31)
        } else {
            (bytes, 0)
        };
        self.tx
            .extend_from_slice(&(flag | bytes.len() as u32).to_be_bytes());
        self.tx.extend(bytes);
        self.flush()
    }
    pub fn receive<T: DeserializeOwned>(&mut self, limit: usize) -> io::Result<Option<T>> {
        self.flush()?;
        if self.last.elapsed() > Duration::from_secs(30) {
            return Err(ErrorKind::TimedOut.into());
        }
        let mut buf = [0u8; 16384];
        loop {
            if self.rx.len() >= 4 {
                let header = u32::from_be_bytes(self.rx[..4].try_into().unwrap());
                let n = (header & 0x7fff_ffff) as usize;
                if n > limit {
                    return Err(ErrorKind::InvalidData.into());
                }
                if self.rx.len() >= 4 + n {
                    let body = &self.rx[4..4 + n];
                    let unpacked;
                    let v = if header >> 31 == 1 {
                        unpacked = miniz_oxide::inflate::decompress_to_vec_with_limit(body, limit)
                            .map_err(|_| ErrorKind::InvalidData)?;
                        serde_json::from_slice(&unpacked)?
                    } else {
                        serde_json::from_slice(body)?
                    };
                    self.rx.drain(..4 + n);
                    self.last = Instant::now();
                    return Ok(Some(v));
                }
            }
            match self.socket.read(&mut buf) {
                Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
                Ok(n) => self.rx.extend_from_slice(&buf[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(None),
                Err(e) => return Err(e),
            }
        }
    }
}
