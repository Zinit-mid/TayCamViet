import React,{useEffect,useState} from 'react'
import {createRoot} from 'react-dom/client'
import {invoke} from '@tauri-apps/api/core'
import {listen} from '@tauri-apps/api/event'
import './style.css'

const tabs = {home:'QuestLens',controller:'Tay Cầm Việt',settings:'Cài đặt'}
function Hub(){
 const [tab,select]=useState(new URLSearchParams(location.search).get('tab')||'home')
 const [status,setStatus]=useState('')
 const [busy,setBusy]=useState(false)
 useEffect(()=>{
   const off=listen<string>('navigate',e=>select(e.payload))
   return ()=>{void off.then(f=>f())}
 },[])
 async function launch(){
   setBusy(true)
   try{
     setStatus(await invoke<boolean>('open_controller')?'Đã mở Tay Cầm Việt.':'Tay Cầm Việt đang chạy. Bạn có thể mở lại từ khay hệ thống.')
   }catch(e){setStatus(String(e))}finally{setBusy(false)}
 }
 return <div className="flex h-screen">
   <aside className="flex flex-col gap-2 p-5 w-56 shrink-0">
     <strong className="text-xl my-6 px-3">◈　QuestLens</strong>
     {Object.entries(tabs).map(([id,name])=><button key={id} aria-pressed={tab===id} onClick={()=>select(id)}>{name}</button>)}
     <button className="mt-auto" onClick={()=>invoke('minimize_to_tray').catch(e=>setStatus(String(e)))}>↘　Thu vào khay</button>
   </aside>
   <main className="grow p-10 overflow-auto">
     <header className="flex justify-between mb-12"><small>TRUNG TÂM TRÒ CHƠI</small><small>v0.1.0　•　THỬ NGHIỆM</small></header>
     {tab==='home'?<>
       <section className="hero"><small>HỒ SƠ DỰ KIẾN　/　01</small><h1>Crimson Desert</h1>
       <p>Nhận diện nhiệm vụ và tra cứu hướng dẫn đang được phát triển.</p></section>
       <button className="w-full mt-5 panel" onClick={()=>select('controller')}><span className="float-right">→</span>Tay Cầm Việt<p>Kiểm tra kết nối, gán nút và quản lý hồ sơ.</p></button>
     </>:tab==='controller'?<>
       <small>THIẾT BỊ　/　WINDOWS</small><h1>Tay Cầm Việt</h1>
       <section><h2>Quản lý tay cầm</h2><p>Mở giao diện gốc trong cửa sổ riêng. Ứng dụng sử dụng hồ sơ hiện có và tiếp tục chạy khi bạn đóng Hub.</p>
       <p>Thiết bị　·　Hồ sơ　·　HidHide　·　Nhật ký　·　Cập nhật　·　Kiểm tra</p>
       <button className="primary mt-6" disabled={busy} onClick={launch}>Mở Tay Cầm Việt ↗</button></section>
     </>:<><h1>Cài đặt</h1><section><h2>Chạy nền</h2><p>Đóng Hub để giải phóng cửa sổ. Nhấp biểu tượng trong khay để mở lại. Nhấp chuột phải và chọn “Thoát QuestLens” để dừng Hub.</p>
     <h2>Dữ liệu</h2><p>Bản này chưa chụp màn hình hoặc gửi ảnh lên dịch vụ AI.</p></section></>}
     <p role="status">{status}</p>
   </main>
 </div>
}
createRoot(document.getElementById('root')!).render(<Hub/>)

