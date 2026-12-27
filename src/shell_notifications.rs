//! Receives native Shell change notifications on a dedicated message-only window.
use std::{ffi::c_void, sync::{mpsc::{self, Receiver, Sender}, Mutex, OnceLock}, thread};
use eframe::egui;

type Hwnd = *mut c_void;
type Hinstance = *mut c_void;
type WndProc = Option<unsafe extern "system" fn(Hwnd,u32,usize,isize)->isize>;
#[repr(C)] struct WndClass { style:u32, proc:WndProc, cls_extra:i32, wnd_extra:i32, instance:Hinstance, icon:*mut c_void, cursor:*mut c_void, background:*mut c_void, menu:*const u16, class:*const u16 }
#[repr(C)] struct Msg { hwnd:Hwnd, message:u32, wparam:usize, lparam:isize, time:u32, pt_x:i32, pt_y:i32 }
#[repr(C)] struct Entry { pidl:*mut c_void, recursive:i32 }
#[link(name="user32")] unsafe extern "system" {
 fn RegisterClassW(c:*const WndClass)->u16; fn CreateWindowExW(ex:u32,class:*const u16,name:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:Hwnd,menu:*mut c_void,inst:Hinstance,param:*mut c_void)->Hwnd;
 fn GetMessageW(msg:*mut Msg,hwnd:Hwnd,min:u32,max:u32)->i32; fn TranslateMessage(msg:*const Msg)->i32; fn DispatchMessageW(msg:*const Msg)->isize; fn DefWindowProcW(hwnd:Hwnd,msg:u32,w:usize,l:isize)->isize; fn PostQuitMessage(code:i32);
}
#[link(name="shell32")] unsafe extern "system" { fn SHChangeNotifyRegister(hwnd:Hwnd,flags:i32,events:i32,msg:u32,count:i32,entries:*const Entry)->u32; fn SHChangeNotifyDeregister(id:u32)->i32; }
const WM_APP:u32=0x8000; const CHANGE_MSG:u32=WM_APP+41; const WM_DESTROY:u32=2;
static TARGET:OnceLock<Mutex<Option<(Sender<()>,egui::Context)>>>=OnceLock::new();
unsafe extern "system" fn wndproc(hwnd:Hwnd,msg:u32,w:usize,l:isize)->isize {
 if msg==CHANGE_MSG { if let Some(lock)=TARGET.get() { if let Ok(guard)=lock.lock() { if let Some((tx,ctx))=guard.as_ref() { let _=tx.send(()); ctx.request_repaint(); } } } return 0; }
 if msg==WM_DESTROY { unsafe { PostQuitMessage(0); } return 0; }
 unsafe { DefWindowProcW(hwnd,msg,w,l) }
}
pub fn start(ctx:egui::Context)->Receiver<()> {
 let (tx,rx)=mpsc::channel();
 let _=TARGET.set(Mutex::new(Some((tx,ctx))));
 thread::Builder::new().name("RustRecycle-ShellNotify".into()).spawn(|| unsafe {
  let class:Vec<u16>="RustRecycleShellNotify".encode_utf16().chain([0]).collect();
  let wc=WndClass{style:0,proc:Some(wndproc),cls_extra:0,wnd_extra:0,instance:std::ptr::null_mut(),icon:std::ptr::null_mut(),cursor:std::ptr::null_mut(),background:std::ptr::null_mut(),menu:std::ptr::null(),class:class.as_ptr()};
  if RegisterClassW(&wc)==0 { return; }
  let hwnd=CreateWindowExW(0,class.as_ptr(),class.as_ptr(),0,0,0,0,0,(-3isize) as Hwnd,std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null_mut());
  if hwnd.is_null(){return;}
  let entry=Entry{pidl:std::ptr::null_mut(),recursive:1};
  let registration=SHChangeNotifyRegister(hwnd,3,0x7fffffff,CHANGE_MSG,1,&entry);
  if registration==0{return;}
  let mut msg=Msg{hwnd:std::ptr::null_mut(),message:0,wparam:0,lparam:0,time:0,pt_x:0,pt_y:0};
  while GetMessageW(&mut msg,std::ptr::null_mut(),0,0)>0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
  let _=SHChangeNotifyDeregister(registration);
 }).ok();
 rx
}
