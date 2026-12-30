import AppKit
import Foundation
struct Space: Decodable {
 let id: Int
 let display: Int
 let focused: Bool
 enum CodingKeys: String,CodingKey {case id,display; case focused="has-focus"}
}
let home=FileManager.default.homeDirectoryForCurrentUser
let base=home.appendingPathComponent(".config/pluto-mac")
func spaces() -> [Space] {
 let proc=Process(), output=Pipe()
 proc.executableURL=home.appendingPathComponent(".local/bin/yabai")
 proc.arguments=["-m","query","--spaces"]
 proc.standardOutput=output
 proc.standardError=FileHandle.nullDevice
 do {
  try proc.run()
  let data=output.fileHandleForReading.readDataToEndOfFile()
  proc.waitUntilExit()
  return try JSONDecoder().decode([Space].self,from:data)
 } catch {return []}
}
func target(_ rows:[Space],_ start:Int,_ direction:Int) -> Int? {
 let chain=rows.filter{$0.display==rows.first(where:{$0.focused})?.display}
 guard chain.count>1,chain.first(where:{$0.focused})?.id==start else{return nil}
 if direction<0 && chain.first?.id==start {return chain.last?.id}
 if direction>0 && chain.last?.id==start {return chain.first?.id}
 return nil
}
let q=DispatchQueue(label:"pluto.wrap")
final class Edge {
 var origin:Int?
 var generation=0
 func begin(){
  generation += 1
  origin=spaces().first(where:{$0.focused})?.id
 }
 func end(_ steps:Int){
  guard let from=origin,steps != 0 else {origin=nil;return}
  origin=nil
  let token=generation
  let natural=(UserDefaults.standard.object(forKey:"com.apple.swipescrolldirection") as? Bool) ?? true
  let direction=natural ? -steps : steps
  q.asyncAfter(deadline:.now()+0.16){
   guard token==self.generation, !FileManager.default.fileExists(atPath:base.appendingPathComponent("disabled").path),
    let to=target(spaces(),from,direction) else {return}
   let task=Process()
   task.executableURL=base.appendingPathComponent("desktop")
   task.arguments=["wrap","\(from):\(to)"]
   try? task.run()
  }
 }
}
func check(){
 let first=Space(id:1,display:1,focused:true)
 let middle=Space(id:2,display:1,focused:false)
 let end=Space(id:3,display:1,focused:false)
 let last=Space(id:3,display:1,focused:true)
 let start=Space(id:1,display:1,focused:false)
 precondition(target([first,middle,end],1,-1)==3)
 precondition(target([start,middle,last],3,1)==1)
 precondition(target([first,middle,end],1,1)==nil)
 precondition(target([start,middle,last],1,-1)==nil)
 precondition(target([first],1,-1)==nil)
 for count in 2...5 {
  for sign:Float in [-1,1] {
   let d=SwipeDetector()
   let t=UnsafeMutablePointer<MTTouch>.allocate(capacity:count)
   defer{t.deallocate()}
   memset(t,0,MemoryLayout<MTTouch>.stride*count)
   for j in 0..<count {t[j].state=4;t[j].identifier=Int32(j);t[j].normalized.position.horizontal=0.5}
   _=d.process(touches:t,count:count)
   for j in 0..<count {t[j].normalized.position.horizontal += sign*0.23}
   _=d.process(touches:t,count:count)
   let e=d.process(touches:nil,count:0)
   if count==3 || count==4 {precondition(e == [.ended(.horizontal,steps:Int(sign))])} else {precondition(e.isEmpty)}
  }
 }
 print("Edge and gesture checks passed")
}
if CommandLine.arguments.contains("--check"){check();exit(0)}
let edge=Edge()
MainActor.assumeIsolated {
let monitor=TrackpadSwipeMonitor()
monitor.onSwipeEvent={ event in
 switch event {
 case .began(.horizontal):q.async{edge.begin()}
 case .ended(.horizontal,let steps):q.async{edge.end(steps)}
 default:break
 }
}
guard monitor.start() else{NSLog("Trackpad unavailable");exit(1)}
NSLog("Pluto wrap active")
withExtendedLifetime(monitor){RunLoop.main.run()}
}
