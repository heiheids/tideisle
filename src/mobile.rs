//! 在引擎帧间保留同一指针的全部事件，避免快速点按只剩 Ended。
use macroquad::{miniquad as mq, prelude::*, input::utils};
use crate::{input::{Controls,View},touch::{Pad,Screen}};
#[derive(Default)]
struct Queue(Vec<Touch>);
impl mq::EventHandler for Queue {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn touch_event(&mut self,phase:mq::TouchPhase,id:u64,x:f32,y:f32){
        self.0.push(Touch{phase:phase.into(),id,position:vec2(x,y)/mq::window::dpi_scale()});
    }
}
pub struct Input { id:usize, queue:Queue, pub pad:Pad }
impl Input {
    pub fn new()->Self {
        simulate_mouse_with_touch(false);
        Self{id:utils::register_input_subscriber(),queue:Queue::default(),pad:Pad::default()}
    }
    pub fn read(&mut self,c:&mut Controls,screen:Screen,v:&View){
        utils::repeat_all_miniquad_input(&mut self.queue,self.id);
        self.pad.update(c,screen,v,&self.queue.0,get_time());
        self.queue.0.clear();
    }
}
