//! Receives native Shell change notifications on a dedicated message-only window.
use std::{ffi::c_void, sync::{mpsc::{self, Receiver, SyncSender}, Mutex, OnceLock}, thread};
use eframe::egui;

type Hwnd = *mut c_void;
type Hinstance = *mut c_void;
type WndProc = Option<unsafe extern "system" fn(Hwnd,u32,usize,isize)->isize>;
#[repr(C)] struct WndClass { style:u32, proc:WndProc, cls_extra:i32, wnd_extra:i32, instance:Hinstance, icon:*mut c_void, cursor:*mut c_void, background:*mut c_void, menu:*const u16, class:*const u16 }
#[repr(C)] struct Msg { hwnd:Hwnd, message:u32, wparam:usize, lparam:isize, time:u32, pt_x:i32, pt_y:i32, private:u32 }
#[repr(C)] struct Entry { pidl:*mut c_void, recursive:i32 }
#[link(name="user32")] unsafe extern "system" {
 fn RegisterClassW(c:*const WndClass)->u16; fn CreateWindowExW(ex:u32,class:*const u16,name:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:Hwnd,menu:*mut c_void,inst:Hinstance,param:*mut c_void)->Hwnd;
 fn GetMessageW(msg:*mut Msg,hwnd:Hwnd,min:u32,max:u32)->i32; fn TranslateMessage(msg:*const Msg)->i32; fn DispatchMessageW(msg:*const Msg)->isize; fn DefWindowProcW(hwnd:Hwnd,msg:u32,w:usize,l:isize)->isize; fn PostQuitMessage(code:i32); fn PostMessageW(hwnd:Hwnd,msg:u32,w:usize,l:isize)->i32; fn DestroyWindow(hwnd:Hwnd)->i32; fn UnregisterClassW(class:*const u16,inst:Hinstance)->i32;
}
#[link(name="shell32")] unsafe extern "system" { fn SHGetKnownFolderIDList(id:*const windows::core::GUID,flags:u32,token:*mut c_void,pidl:*mut *mut c_void)->i32; fn SHChangeNotifyRegister(hwnd:Hwnd,flags:i32,events:i32,msg:u32,count:i32,entries:*const Entry)->u32; fn SHChangeNotifyDeregister(id:u32)->i32; fn SHChangeNotification_Lock(change:*mut c_void,pid:u32,items:*mut *mut *mut c_void,event:*mut i32)->*mut c_void; fn SHChangeNotification_Unlock(lock:*mut c_void)->i32; }
#[link(name="kernel32")] unsafe extern "system" { fn GetModuleHandleW(name:*const u16)->Hinstance; }
const WM_APP:u32=0x8000; const CHANGE_MSG:u32=WM_APP+41; const WM_DESTROY:u32=2;
static TARGET:OnceLock<Mutex<Option<(SyncSender<()>,egui::Context)>>>=OnceLock::new();
unsafe extern "system" fn wndproc(hwnd:Hwnd,msg:u32,w:usize,l:isize)->isize {
 if msg==CHANGE_MSG { let mut items = std::ptr::null_mut(); let mut event = 0; let notification=unsafe { SHChangeNotification_Lock(w as *mut c_void,l as u32,&mut items,&mut event) }; if notification.is_null(){return 0;} unsafe { SHChangeNotification_Unlock(notification); } if let Some(lock)=TARGET.get() { if let Ok(guard)=lock.lock() { if let Some((tx,ctx))=guard.as_ref() { if tx.try_send(()).is_ok() { ctx.request_repaint(); } } } } return 0; }
 if msg==WM_DESTROY { unsafe { PostQuitMessage(0); } return 0; }
 unsafe { DefWindowProcW(hwnd,msg,w,l) }
}
pub struct Listener { pub events:Receiver<()>, ready:Receiver<usize>, hwnd:usize, pub active:bool, pub failed:bool, worker:Option<thread::JoinHandle<()>>, stop:std::sync::Arc<std::sync::atomic::AtomicBool> }
impl Listener { pub fn poll(&mut self) { match self.ready.try_recv() { Ok(h)=>{self.hwnd=h; self.active=h!=0; self.failed=h==0;}, Err(mpsc::TryRecvError::Disconnected) if !self.active=>self.failed=true, _=>{} } if self.worker.as_ref().is_some_and(|w|w.is_finished()) { self.active=false; self.failed=true; self.hwnd=0; } } }
impl Drop for Listener { fn drop(&mut self) { self.stop.store(true,std::sync::atomic::Ordering::Release); if self.hwnd==0 && !self.failed { self.hwnd=self.ready.recv_timeout(std::time::Duration::from_millis(250)).unwrap_or(0); } if self.hwnd!=0 { unsafe { PostMessageW(self.hwnd as Hwnd,0x10,0,0); } } if let Some(w)=self.worker.take(){if w.is_finished(){let _=w.join();}} if let Some(t)=TARGET.get(){if let Ok(mut g)=t.lock(){*g=None;}} } }
pub fn start(ctx:egui::Context)->Listener {
 let (tx,rx)=mpsc::sync_channel(1); let (ready_tx,ready)=mpsc::channel();
 let wake=ctx.clone(); let target=TARGET.get_or_init(||Mutex::new(None)); if let Ok(mut g)=target.lock(){*g=Some((tx,ctx));}
 let stop=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)); let worker_stop=stop.clone();
 let worker=thread::Builder::new().name("RustRecycle-ShellNotify".into()).spawn(move || unsafe {
  let _apartment=crate::items::Apartment::new().ok();
  let inst=GetModuleHandleW(std::ptr::null());
  let class:Vec<u16>="RustRecycleShellNotify".encode_utf16().chain([0]).collect();
  let wc=WndClass{style:0,proc:Some(wndproc),cls_extra:0,wnd_extra:0,instance:inst,icon:std::ptr::null_mut(),cursor:std::ptr::null_mut(),background:std::ptr::null_mut(),menu:std::ptr::null(),class:class.as_ptr()};
  if RegisterClassW(&wc)==0 { let _=ready_tx.send(0); wake.request_repaint(); return; }
  let hwnd=CreateWindowExW(0,class.as_ptr(),class.as_ptr(),0,0,0,0,0,(-3isize) as Hwnd,std::ptr::null_mut(),inst,std::ptr::null_mut());
  if hwnd.is_null(){UnregisterClassW(class.as_ptr(),inst); let _=ready_tx.send(0); wake.request_repaint(); return;}
  let mut pidl = std::ptr::null_mut();
  let hr = SHGetKnownFolderIDList(&windows::Win32::UI::Shell::FOLDERID_RecycleBinFolder,0,std::ptr::null_mut(),&mut pidl);
  if hr < 0 || pidl.is_null() { DestroyWindow(hwnd); UnregisterClassW(class.as_ptr(),inst); let _=ready_tx.send(0); wake.request_repaint(); return; }
  let entry=Entry{pidl,recursive:1};
  let registration=SHChangeNotifyRegister(hwnd,0x8003,0x7fffffff,CHANGE_MSG,1,&entry);
  windows::Win32::System::Com::CoTaskMemFree(Some(pidl.cast()));
  if registration==0{DestroyWindow(hwnd); UnregisterClassW(class.as_ptr(),inst); let _=ready_tx.send(0); wake.request_repaint(); return;}
  if ready_tx.send(hwnd as usize).is_err() { SHChangeNotifyDeregister(registration); DestroyWindow(hwnd); UnregisterClassW(class.as_ptr(),inst); return; } wake.request_repaint();
  let mut msg=Msg{hwnd:std::ptr::null_mut(),message:0,wparam:0,lparam:0,time:0,pt_x:0,pt_y:0,private:0};
  while !worker_stop.load(std::sync::atomic::Ordering::Acquire) && GetMessageW(&mut msg,std::ptr::null_mut(),0,0)>0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
  let _=SHChangeNotifyDeregister(registration); DestroyWindow(hwnd); UnregisterClassW(class.as_ptr(),inst); wake.request_repaint();
 }).ok();
 Listener{events:rx,ready,hwnd:0,active:false,failed:worker.is_none(),worker,stop}
}
