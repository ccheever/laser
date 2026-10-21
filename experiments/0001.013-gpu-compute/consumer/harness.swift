// @ref LLP 0001.013#6-open-questions — an actual consumer encoder with bounded admission and measured completion
import CoreGraphics
import CoreImage
import Darwin
import Foundation
import IOSurface
import Metal
import QuartzCore

func now() -> Double { CACurrentMediaTime() }
func emit(_ value: [String: Any]) {
    let data = try! JSONSerialization.data(withJSONObject: value, options: [.sortedKeys])
    FileHandle.standardOutput.write(data)
    FileHandle.standardOutput.write(Data([10]))
}
func check(_ condition: Bool, _ reason: String) {
    if !condition { emit(["type": "failure", "reason": reason]); exit(2) }
}
func usage() -> (cpu: Double, rss: Int64) {
    var value = rusage()
    getrusage(RUSAGE_SELF, &value)
    let user = Double(value.ru_utime.tv_sec) + Double(value.ru_utime.tv_usec) / 1e6
    let system = Double(value.ru_stime.tv_sec) + Double(value.ru_stime.tv_usec) / 1e6
    return (user + system, Int64(value.ru_maxrss))
}

func program(_ w: Int, _ h: Int) -> [Float] {
    let sub: [Float] = [0, 0, Float(w), Float(h)]
    let saturate: [Float] = [0.2126 + 0.7874 * 1.8, 0.7152 - 0.7152 * 1.8, 0.0722 - 0.0722 * 1.8, 0, 0,
                            0.2126 - 0.2126 * 1.8, 0.7152 + 0.2848 * 1.8, 0.0722 - 0.0722 * 1.8, 0, 0,
                            0.2126 - 0.2126 * 1.8, 0.7152 - 0.7152 * 1.8, 0.0722 + 0.9278 * 1.8, 0, 0,
                            0, 0, 0, 1, 0]
    let turn: [Float] = [-0.574, 1.43, 0.144, 0, 0, 0.426, 0.43, 0.144, 0, 0,
                        -0.574, 0.43, 1.144, 0, 0, 0, 0, 0, 1, 0]
    var p = sub + [4]
    p += [0, -1, -3] + sub + [0, 2, 2]
    p += [6, 0, -3] + sub + [0, 6, 6, 0, 10, 0, 0, 0, 0.45]
    p += [5, 1, -3] + sub + [0] + saturate
    p += [5, 2, -3] + sub + [0] + turn
    return p
}

struct Frame {
    let bytes: Data
    let image: CGImage
}
func makeFrame(_ w: Int, _ h: Int, _ frame: Int) -> Frame {
    let ctx = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                        space: CGColorSpace(name: CGColorSpace.sRGB)!,
                        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.scaleBy(x: CGFloat(w) / 240, y: CGFloat(h) / 180)
    let shift = CGFloat(frame * 9)
    ctx.setFillColor(CGColor(srgbRed: 0.31 + Double(frame) * 0.12, green: 0.27, blue: 0.9, alpha: 1))
    ctx.fill(CGRect(x: 30 + shift, y: 30, width: 180 - shift, height: 120))
    ctx.setFillColor(CGColor(srgbRed: 0.99, green: 0.88, blue: 0.28, alpha: 1))
    ctx.fillEllipse(in: CGRect(x: 80 - shift, y: 50 + shift / 2, width: 70, height: 70))
    ctx.setFillColor(CGColor(srgbRed: 0.13, green: 0.83, blue: 0.93, alpha: 0.8))
    ctx.fill(CGRect(x: 150, y: 100 - shift, width: 40, height: 40))
    return Frame(bytes: Data(bytes: ctx.data!, count: w * h * 4), image: ctx.makeImage()!)
}
func imageBytes(_ image: CGImage) -> [UInt8] {
    let ctx = CGContext(data: nil, width: image.width, height: image.height, bitsPerComponent: 8,
                        bytesPerRow: image.width * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!,
                        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
    return Array(UnsafeBufferPointer(start: ctx.data!.assumingMemoryBound(to: UInt8.self), count: image.width * image.height * 4))
}
func difference(_ a: [UInt8], _ b: [UInt8]) -> [String: Any] {
    check(a.count == b.count, "comparison shape")
    var sum: Int64 = 0, maximum = 0, different = 0
    for i in a.indices {
        let delta = abs(Int(a[i]) - Int(b[i]))
        sum += Int64(delta); maximum = max(maximum, delta)
        if delta > 0 { different += 1 }
    }
    return ["mean": Double(sum) / Double(a.count), "max": maximum, "different": different]
}

final class Slot {
    let surface: IOSurface
    let source: MTLTexture
    let pixels: UnsafeMutablePointer<UInt8>
    let count: Int
    var busy = false
    var consumerHeld = false
    init(_ device: MTLDevice, _ w: Int, _ h: Int) {
        surface = IOSurface(properties: [.width: w, .height: h, .bytesPerElement: 4, .pixelFormat: 0x4247_5241])!
        let desc = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .rgba8Unorm, width: w, height: h, mipmapped: false)
        desc.usage = [.shaderRead]; desc.storageMode = .shared
        source = device.makeTexture(descriptor: desc)!
        count = w * h * 4
        pixels = .allocate(capacity: count)
        pixels.initialize(repeating: 0, count: count)
    }
    deinit { pixels.deallocate() }
    func copyToSurface(_ w: Int, _ h: Int) {
        surface.lock(options: [], seed: nil)
        let p = surface.baseAddress.assumingMemoryBound(to: UInt8.self)
        for y in 0..<h { for x in 0..<w {
            let i = (y * w + x) * 4, j = y * surface.bytesPerRow + x * 4
            p[j] = pixels[i + 2]; p[j + 1] = pixels[i + 1]
            p[j + 2] = pixels[i]; p[j + 3] = pixels[i + 3]
        } }
        surface.unlock(options: [], seed: nil)
    }
    func read(_ w: Int, _ h: Int) -> [UInt8] {
        surface.lock(options: .readOnly, seed: nil)
        defer { surface.unlock(options: .readOnly, seed: nil) }
        let p = surface.baseAddress.assumingMemoryBound(to: UInt8.self)
        var out = [UInt8](repeating: 0, count: w * h * 4)
        for y in 0..<h { for x in 0..<w {
            let i = (y * w + x) * 4, j = y * surface.bytesPerRow + x * 4
            out[i] = p[j + 2]; out[i + 1] = p[j + 1]; out[i + 2] = p[j]; out[i + 3] = p[j + 3]
        } }
        return out
    }
}

final class Ticket {
    let id: Int, frame: Int, generation: Int
    let slot: Slot
    let arrival: Double, admission: Double
    var submitted = 0.0
    private let lock = NSLock()
    private var finished = 0.0, deviceSeconds = -1.0, okay = true
    init(_ id: Int, _ frame: Int, _ generation: Int, _ slot: Slot, _ arrival: Double) {
        self.id = id; self.frame = frame; self.generation = generation; self.slot = slot
        self.arrival = arrival; admission = now()
    }
    let semaphore = DispatchSemaphore(value: 0)
    func complete(_ success: Bool, _ gpu: Double = -1) {
        lock.lock(); okay = success; finished = now(); deviceSeconds = gpu; lock.unlock()
        semaphore.signal()
    }
    var ready: Bool { lock.lock(); defer { lock.unlock() }; return finished > 0 }
    func wait() { semaphore.wait(); semaphore.signal() }
    func sample(_ start: Double) -> [Double] {
        wait()
        lock.lock(); defer { lock.unlock() }
        check(okay, "worker or device failure")
        return [Double(id), Double(frame), (arrival - start) * 1000, (admission - start) * 1000,
                (submitted - start) * 1000, (finished - start) * 1000, deviceSeconds * 1000]
    }
}

final class Engine {
    let w: Int, h: Int
    let device: MTLDevice, queue: MTLCommandQueue, filter: SvgFilterMetal
    let frames: [Frame], code: [Float], steps: [SvgFilterMetal.Step]
    let slots: [Slot]
    var resident: [MTLTexture] = []
    let software: CIContext
    var generation = 0, open = true, published = 0, suppressed = 0, lastPublished = -1
    init(_ width: Int, _ height: Int, _ depth: Int, _ makeResident: Bool = false) {
        w = width; h = height
        check(SvgFilterGPU.metal != nil && SvgFilterMetal.shared != nil, "production Metal encoder unavailable")
        device = SvgFilterGPU.metal!.device; queue = SvgFilterGPU.metal!.queue; filter = SvgFilterMetal.shared!
        frames = (0..<4).map { makeFrame(width, height, $0) }
        code = program(width, height)
        steps = SvgFilterMetal.steps(code, scale: 1)!
        let slotDevice = device
        slots = (0..<depth).map { _ in Slot(slotDevice, width, height) }
        software = CIContext(options: [.useSoftwareRenderer: true, .workingColorSpace: CGColorSpace(name: CGColorSpace.sRGB)!,
                                       .outputColorSpace: CGColorSpace(name: CGColorSpace.sRGB)!, .workingFormat: CIFormat.RGBA8.rawValue])
        if makeResident {
            for frame in frames {
                let desc = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .rgba8Unorm, width: width, height: height, mipmapped: false)
                desc.usage = [.shaderRead]; desc.storageMode = .private
                let tex = device.makeTexture(descriptor: desc)!
                frame.bytes.withUnsafeBytes { slots[0].source.replace(region: MTLRegionMake2D(0, 0, width, height), mipmapLevel: 0,
                                                                      withBytes: $0.baseAddress!, bytesPerRow: width * 4) }
                let cb = queue.makeCommandBuffer()!, blit = cb.makeBlitCommandEncoder()!
                blit.copy(from: slots[0].source, sourceSlice: 0, sourceLevel: 0, sourceOrigin: MTLOrigin(x: 0, y: 0, z: 0),
                          sourceSize: MTLSize(width: width, height: height, depth: 1), to: tex, destinationSlice: 0,
                          destinationLevel: 0, destinationOrigin: MTLOrigin(x: 0, y: 0, z: 0))
                blit.endEncoding(); cb.commit(); cb.waitUntilCompleted()
                check(cb.status == .completed, "resident initialization")
                resident.append(tex)
            }
        }
    }
    var available: Slot? { slots.first { !$0.busy && !$0.consumerHeld } }
    var poolBytes: Int {
        slots.reduce(0) { $0 + $1.count * 2 + $1.surface.bytesPerRow * h } + resident.count * w * h * 4 + frames.count * w * h * 4
    }
    func start(_ arm: String, _ slot: Slot, _ id: Int, _ arrival: Double, _ event: MTLSharedEvent? = nil,
               _ alternateSteps: [SvgFilterMetal.Step]? = nil) -> Ticket? {
        guard open, !slot.busy, !slot.consumerHeld else { return nil }
        slot.busy = true
        let frame = id % frames.count, item = frames[frame]
        let ticket = Ticket(id, frame, generation, slot, arrival)
        if arm == "cpu" || arm == "software_ci" {
            ticket.submitted = now()
            DispatchQueue.global(qos: .userInitiated).async { [self] in
                autoreleasepool {
                    var okay = true
                    if arm == "cpu" {
                        item.bytes.copyBytes(to: slot.pixels, count: slot.count)
                        okay = code.withUnsafeBufferPointer {
                            exact_svg_raster_filter($0.baseAddress, $0.count, slot.pixels, w, h, 0, 0, 1, 1) == 0
                        }
                    } else {
                        let result = SvgFilterGPU.chain(code, source: CIImage(cgImage: item.image), w: w, h: h,
                                                        origin: .zero, scale: CGSize(width: 1, height: 1)).result!
                        software.render(result.0, toBitmap: slot.pixels, rowBytes: w * 4,
                                        bounds: CGRect(x: 0, y: 0, width: w, height: h), format: .RGBA8,
                                        colorSpace: CGColorSpace(name: CGColorSpace.sRGB)!)
                    }
                    slot.copyToSurface(w, h)
                    ticket.complete(okay)
                }
            }
        } else if arm == "ci" {
            let result = SvgFilterGPU.chain(code, source: CIImage(cgImage: item.image), w: w, h: h,
                                            origin: .zero, scale: CGSize(width: 1, height: 1)).result!
            guard let task = SvgFilterGPU.start(result.0, linear: result.1, size: CGSize(width: w, height: h), into: slot.surface) else {
                check(false, "Core Image start"); return nil
            }
            ticket.submitted = now()
            DispatchQueue.global(qos: .userInitiated).async {
                do { _ = try task.waitUntilCompleted(); ticket.complete(true) }
                catch { ticket.complete(false) }
            }
        } else {
            let src: MTLTexture
            if arm == "resident" { src = resident[frame] }
            else {
                item.bytes.withUnsafeBytes { slot.source.replace(region: MTLRegionMake2D(0, 0, w, h), mipmapLevel: 0,
                                                                 withBytes: $0.baseAddress!, bytesPerRow: w * 4) }
                src = slot.source
            }
            let cb = queue.makeCommandBuffer()!
            if let event { cb.encodeWaitForEvent(event, value: 1) }
            check(filter.encode(alternateSteps ?? steps, source: src, into: slot.surface, on: cb), "production encode")
            cb.addCompletedHandler { done in ticket.complete(done.status == .completed, done.gpuEndTime - done.gpuStartTime) }
            ticket.submitted = now(); cb.commit()
        }
        return ticket
    }
    // @ref LLP 0001.002#88-resources — logical close refuses publication, retirement alone releases the slot
    func retire(_ ticket: Ticket) {
        ticket.wait()
        _ = ticket.sample(0)
        check(ticket.slot.busy, "double retirement")
        if open && ticket.generation == generation && ticket.id > lastPublished {
            published += 1; lastPublished = ticket.id
        } else { suppressed += 1 }
        ticket.slot.busy = false
    }
    func close() { open = false; generation += 1 }
    func cancelPending() { generation += 1 }
    func serial(_ arm: String, _ id: Int) -> [UInt8] {
        let t = start(arm, slots[0], id, now())!
        t.wait(); let output = t.slot.read(w, h); retire(t)
        return output
    }
    func reference(_ frame: Int) -> [UInt8] {
        let image = SvgFilterGPU.run(code, source: frames[frame].image, origin: .zero, scale: CGSize(width: 1, height: 1))!
        return imageBytes(image)
    }
}

final class RenderLoad {
    private let lock = NSLock(), ended = DispatchSemaphore(value: 0)
    private var active = true, completed = 0, gpu = 0.0
    let queue: MTLCommandQueue, target: MTLTexture, pipe: MTLRenderPipelineState
    init(_ device: MTLDevice) {
        queue = device.makeCommandQueue()!
        let source = """
        #include <metal_stdlib>
        using namespace metal;
        vertex float4 vs(uint i [[vertex_id]]) { float2 p=float2((i<<1)&2,i&2); return float4(p*2-1,0,1); }
        fragment float4 fs(float4 p [[position]]) {
            float v=p.x*0.013+p.y*0.017;
            for(uint i=0;i<16;i++) v=sin(v+float(i)*0.173);
            return float4(abs(v)*0.001,0.001,0.001,0.001);
        }
        """
        let lib = try! device.makeLibrary(source: source, options: nil)
        let d = MTLRenderPipelineDescriptor()
        d.vertexFunction = lib.makeFunction(name: "vs"); d.fragmentFunction = lib.makeFunction(name: "fs")
        d.colorAttachments[0].pixelFormat = .rgba16Float
        d.colorAttachments[0].isBlendingEnabled = true
        d.colorAttachments[0].sourceRGBBlendFactor = .one; d.colorAttachments[0].destinationRGBBlendFactor = .one
        pipe = try! device.makeRenderPipelineState(descriptor: d)
        let td = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .rgba16Float, width: 1024, height: 1024, mipmapped: false)
        td.storageMode = .private; td.usage = [.renderTarget]
        target = device.makeTexture(descriptor: td)!
    }
    func start() {
        DispatchQueue.global(qos: .userInitiated).async { [self] in
            while true {
                lock.lock(); let run = active; lock.unlock()
                if !run { break }
                autoreleasepool {
                    let cb = queue.makeCommandBuffer()!, pass = MTLRenderPassDescriptor()
                    pass.colorAttachments[0].texture = target
                    pass.colorAttachments[0].loadAction = .clear; pass.colorAttachments[0].storeAction = .store
                    let e = cb.makeRenderCommandEncoder(descriptor: pass)!
                    e.setRenderPipelineState(pipe)
                    for _ in 0..<16 { e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3) }
                    e.endEncoding(); cb.commit(); cb.waitUntilCompleted()
                    check(cb.status == .completed, "render contention failed")
                    lock.lock(); completed += 1; gpu += cb.gpuEndTime - cb.gpuStartTime; lock.unlock()
                }
            }
            ended.signal()
        }
    }
    func stats() -> (Int, Double) { lock.lock(); defer { lock.unlock() }; return (completed, gpu) }
    func stop() { lock.lock(); active = false; lock.unlock(); ended.wait() }
}

func preflight() {
    var comparisons = 0
    for (w, h) in [(17, 13), (257, 193), (240, 180), (800, 600), (1600, 1200)] {
        autoreleasepool {
            let e = Engine(w, h, 8, true)
            let expected = (0..<4).map { e.serial("metal", $0) }
            for f in 0..<4 {
                let reference = e.reference(f)
                for arm in ["metal", "cpu", "software_ci", "ci", "resident"] {
                    let output = arm == "metal" ? expected[f] : e.serial(arm, f)
                    let delta = difference(output, reference)
                    emit(["type": "quality", "width": w, "height": h, "frame": f, "arm": arm,
                          "relation": "mean_absolute_channel_error_less_than_1.5", "delta": delta,
                          "eligible": (delta["mean"] as! Double) < 1.5])
                    if arm == "metal" || arm == "resident" { check((delta["mean"] as! Double) < 1.5, "incumbent rendering relation") }
                }
            }
            for depth in [1, 2, 4, 8] {
                var jobs: [Ticket] = []
                func finish() {
                    let t = jobs.removeFirst(); t.wait()
                    check(t.slot.read(w, h) == expected[t.frame], "queued output differs from serial Metal")
                    e.retire(t); comparisons += 1
                }
                for id in 0..<24 {
                    if jobs.count == depth { finish() }
                    jobs.append(e.start("metal", e.available!, id, now())!)
                }
                while !jobs.isEmpty { finish() }
            }
            check(expected[0] != expected[1], "frame identity negative control is weak")
            var bad = e.steps
            if case .matrix(var matrix) = bad[3] { matrix[0] += 2; bad[3] = .matrix(matrix) }
            let wrong = e.start("metal", e.available!, 0, now(), nil, bad)!
            wrong.wait()
            check(wrong.slot.read(w, h) != expected[0], "wrong coefficient undetected")
            e.retire(wrong)
        }
    }
    let e = Engine(240, 180, 4), event = e.device.makeSharedEvent()!
    let jobs = (0..<4).map { e.start("metal", e.slots[$0], $0, now(), event)! }
    check(jobs.allSatisfy { !$0.ready }, "event did not hold work")
    check(e.start("metal", e.slots[0], 5, now()) == nil, "in-flight reuse admitted")
    e.cancelPending()
    check(e.slots.allSatisfy { $0.busy }, "cancellation released pending leases")
    // The deliberately invalid state is inspected, never submitted to the device.
    let prematureReleaseWouldBeLegal = jobs[0].ready && !e.slots[0].busy
    check(!prematureReleaseWouldBeLegal, "premature-release control undetected")
    event.signaledValue = 1
    jobs.forEach { e.retire($0) }
    check(e.published == 0 && e.suppressed == 4 && e.slots.allSatisfy { !$0.busy }, "cancelled generation published or leaked")
    let fresh = e.start("metal", e.slots[0], 4, now())!
    fresh.wait()
    let expected = fresh.slot.read(e.w, e.h)
    // A real downstream GPU reader can outlive the producing command buffer.
    fresh.slot.consumerHeld = true
    e.retire(fresh)
    let readerGate = e.device.makeSharedEvent()!, readerQueue = e.device.makeCommandQueue()!
    let desc = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .bgra8Unorm, width: e.w, height: e.h, mipmapped: false)
    desc.usage = [.shaderRead]; desc.storageMode = .shared
    let source = e.device.makeTexture(descriptor: desc, iosurface: fresh.slot.surface, plane: 0)!
    let rowBytes = ((e.w * 4 + 255) / 256) * 256
    let destination = e.device.makeBuffer(length: rowBytes * e.h, options: .storageModeShared)!
    let reader = readerQueue.makeCommandBuffer()!
    reader.encodeWaitForEvent(readerGate, value: 1)
    let blit = reader.makeBlitCommandEncoder()!
    blit.copy(from: source, sourceSlice: 0, sourceLevel: 0, sourceOrigin: MTLOrigin(x: 0, y: 0, z: 0),
              sourceSize: MTLSize(width: e.w, height: e.h, depth: 1), to: destination, destinationOffset: 0,
              destinationBytesPerRow: rowBytes, destinationBytesPerImage: rowBytes * e.h)
    blit.endEncoding(); reader.commit()
    check(e.start("metal", fresh.slot, 5, now()) == nil, "producer completion recycled a surface with a pending reader")
    readerGate.signaledValue = 1; reader.waitUntilCompleted()
    check(reader.status == .completed && fresh.slot.read(e.w, e.h) == expected, "downstream reader lifetime")
    let copied = destination.contents().assumingMemoryBound(to: UInt8.self)
    for y in 0..<e.h { for x in 0..<e.w {
        let a = (y * e.w + x) * 4, b = y * rowBytes + x * 4
        check(copied[b] == expected[a + 2] && copied[b + 1] == expected[a + 1]
              && copied[b + 2] == expected[a] && copied[b + 3] == expected[a + 3], "pending reader saw overwritten output")
    } }
    fresh.slot.consumerHeld = false
    let closingGate = e.device.makeSharedEvent()!
    let closing = e.start("metal", fresh.slot, 5, now(), closingGate)!
    e.close()
    check(e.start("metal", e.slots[1], 6, now()) == nil && closing.slot.busy, "close admitted work or released its lease")
    closingGate.signaledValue = 1; e.retire(closing)
    check(e.published == 1 && e.suppressed == 5, "close published a late frame")
    emit(["type": "preflight", "passed": true, "queued_exact_comparisons": comparisons,
          "lifecycle_pending": jobs.count, "cancelled_generation_suppressed": 4, "closed_generation_suppressed": 1,
          "downstream_reader_preserved": true,
          "negative_controls": ["wrong_frame", "wrong_coefficient", "premature_release_model"]])
}

func bench(_ arm: String, _ w: Int, _ h: Int, _ depth: Int, _ duration: Double, _ hz: Double, _ contention: Bool) {
    let setup = now(), e = Engine(w, h, depth, arm == "resident")
    let expected = (0..<4).map { e.serial(arm, $0) }
    let oracle = e.reference(0), delta = difference(expected[0], oracle)
    let eligible = (delta["mean"] as! Double) < 1.5
    for id in 0..<4 { _ = e.serial(arm, id) }
    e.lastPublished = -1; e.published = 0; e.suppressed = 0
    let load = contention ? RenderLoad(e.device) : nil
    load?.start()
    let loadBefore = load?.stats() ?? (0, 0.0)
    let thermalBefore = ProcessInfo.processInfo.thermalState.rawValue
    let setupSeconds = now() - setup, before = usage(), start = now(), end = start + duration
    var jobs: [Ticket] = [], samples: [[Double]] = [], offered = 0, superseded = 0, maximum = 0
    var pending: (Int, Double)?, last: Ticket?
    var producerWait = 0.0
    func finish(_ index: Int) {
        let t = jobs.remove(at: index)
        samples.append(t.sample(start)); e.retire(t); last = t
    }
    if hz == 0 {
        while now() < end && offered < 100_000 {
            let arrival = now()
            if jobs.count == depth { let t = now(); finish(0); producerWait += now() - t }
            let t = e.start(arm, e.available!, offered, arrival)!
            offered += 1; jobs.append(t); maximum = max(maximum, jobs.count)
        }
    } else {
        while now() < end {
            var i = 0
            while i < jobs.count { if jobs[i].ready { finish(i) } else { i += 1 } }
            let time = min(now(), end)
            while start + Double(offered) / hz <= time && start + Double(offered) / hz < end {
                if pending != nil { superseded += 1 }
                pending = (offered, start + Double(offered) / hz); offered += 1
            }
            if let p = pending, let slot = e.available {
                jobs.append(e.start(arm, slot, p.0, p.1)!); pending = nil
                maximum = max(maximum, jobs.count)
            }
            Thread.sleep(forTimeInterval: min(0.0002, max(0.00001, start + Double(offered) / hz - now())))
        }
        // Account for every scheduled arrival, even if host scheduling overshot the deadline.
        while start + Double(offered) / hz < end {
            if pending != nil { superseded += 1 }
            pending = (offered, start + Double(offered) / hz); offered += 1
        }
        if let p = pending {
            if e.available == nil { finish(0) }
            jobs.append(e.start(arm, e.available!, p.0, p.1)!); pending = nil
        }
    }
    while !jobs.isEmpty { finish(0) }
    let wall = now() - start, after = usage(), loadAfter = load?.stats() ?? (0, 0.0)
    load?.stop()
    check(offered == samples.count + superseded, "offered accounting")
    check(maximum <= depth && e.slots.allSatisfy { !$0.busy }, "queue bound or retirement")
    if let last { check(last.slot.read(w, h) == expected[last.frame], "final output differs from warmed reference") }
    emit(["type": "benchmark", "arm": arm, "width": w, "height": h, "depth": depth, "hz": hz,
          "contention": contention, "boundary": arm == "resident" ? "resident_texture_to_completed_iosurface" : "cpu_rgba_to_completed_iosurface",
          "duration_requested_s": duration, "wall_s_including_drain": wall, "setup_and_oracle_s": setupSeconds,
          "completed": samples.count, "offered": offered, "superseded": superseded,
          "published": e.published, "out_of_order_suppressed": e.suppressed, "maximum_in_flight": maximum,
          "pending_capacity": hz == 0 ? 0 : 1, "producer_wait_s": producerWait,
          "pool_payload_bytes": e.poolBytes, "metal_allocated_bytes_after": e.device.currentAllocatedSize,
          "process_cpu_s": after.cpu - before.cpu, "process_peak_rss_bytes": after.rss,
          "quality_frame0": delta, "eligible_frame0": eligible, "last_output_exact": true,
          "thermal_state_before": thermalBefore, "thermal_state_after": ProcessInfo.processInfo.thermalState.rawValue,
          "render_load_completed": loadAfter.0 - loadBefore.0, "render_load_gpu_s": loadAfter.1 - loadBefore.1,
          "sample_columns": ["id", "fixture", "arrival_ms", "admission_ms", "submitted_ms", "completed_ms", "gpu_ms"],
          "samples": samples])
}

@main struct Main {
    static func main() {
        let args = CommandLine.arguments
        emit(["type": "environment", "device": MTLCreateSystemDefaultDevice()!.name,
              "cpu_count": ProcessInfo.processInfo.processorCount, "memory": ProcessInfo.processInfo.physicalMemory,
              "os": ProcessInfo.processInfo.operatingSystemVersionString, "pid": getpid()])
        if args.count == 2 && args[1] == "preflight" { preflight() }
        else {
            check(args.count == 9 && args[1] == "bench", "bench ARM WIDTH HEIGHT DEPTH SECONDS HZ CONTENTION")
            let arm = args[2], w = Int(args[3])!, h = Int(args[4])!, depth = Int(args[5])!, seconds = Double(args[6])!, hz = Double(args[7])!
            check(["cpu", "software_ci", "ci", "metal", "resident"].contains(arm), "unknown arm")
            check(w > 0 && h > 0 && w * h <= 2_100_000 && (1...8).contains(depth) && seconds > 0 && seconds <= 30 && hz >= 0 && hz <= 10_000, "bounded arguments")
            bench(arm, w, h, depth, seconds, hz, args[8] == "1")
        }
        emit(["type": "complete", "passed": true])
    }
}
