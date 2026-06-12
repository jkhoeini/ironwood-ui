import AppKit
import Foundation

// MARK: - Flipped NSView (top-left origin, matching Taffy)

class FlippedView: NSView {
    override var isFlipped: Bool { true }
}

// MARK: - Event Helpers

class ButtonTarget: NSObject {
    let viewId: UInt64
    weak var backend: IronwoodBackend?

    init(viewId: UInt64, backend: IronwoodBackend) {
        self.viewId = viewId
        self.backend = backend
    }

    @objc func clicked(_ sender: Any?) {
        backend?.fireEvent(viewId: viewId, type: "click")
    }
}

class TextFieldDelegate: NSObject, NSTextFieldDelegate {
    let viewId: UInt64
    weak var backend: IronwoodBackend?

    init(viewId: UInt64, backend: IronwoodBackend) {
        self.viewId = viewId
        self.backend = backend
    }

    func controlTextDidChange(_ obj: Notification) {
        guard let field = obj.object as? NSTextField else { return }
        backend?.fireEvent(viewId: viewId, type: "text_change", text: field.stringValue)
    }
}

class WindowDelegate: NSObject, NSWindowDelegate {
    weak var backend: IronwoodBackend?

    func windowWillClose(_ notification: Notification) {
        NSApp.stop(nil)
    }

    func windowDidResize(_ notification: Notification) {
        guard let window = notification.object as? NSWindow,
              let backend = backend else { return }
        let size = window.contentView?.bounds.size ?? window.frame.size
        backend.pendingWidth = size.width
        backend.pendingHeight = size.height
        if let rootView = backend.views[0] {
            rootView.frame = NSRect(origin: .zero, size: size)
        }
        backend.fireEvent(viewId: 0, type: "resize",
                          width: Float(size.width), height: Float(size.height))
    }
}

// MARK: - Backend

final class IronwoodBackend {
    var views: [UInt64: NSView] = [:]
    var buttonTargets: [UInt64: ButtonTarget] = [:]
    var textDelegates: [UInt64: TextFieldDelegate] = [:]
    var scrollDocViews: [UInt64: FlippedView] = [:]
    var iconSymbolNames: [UInt64: String] = [:]
    var iconSymbolSizes: [UInt64: CGFloat] = [:]
    var iconSymbolWeights: [UInt64: UInt16] = [:]

    var window: NSWindow?
    var windowDelegate: WindowDelegate?
    var eventCallback: IWEventCallbackFn?
    var eventCallbackCtx: UnsafeMutableRawPointer?

    var pendingTitle: String = "Ironwood"
    var pendingWidth: CGFloat = 800
    var pendingHeight: CGFloat = 600

    init() {
        let rootView = FlippedView()
        views[0] = rootView
    }

    // MARK: View Creation

    func createView(id: UInt64, tag: String) {
        let view: NSView
        switch tag {
        case "text":
            let label = NSTextField(labelWithString: "")
            label.isEditable = false
            label.isBordered = false
            label.drawsBackground = false
            label.lineBreakMode = .byWordWrapping
            view = label

        case "button":
            let button = NSButton(title: "", target: nil, action: nil)
            button.bezelStyle = .push
            button.isBordered = true
            button.focusRingType = .none
            let target = ButtonTarget(viewId: id, backend: self)
            button.target = target
            button.action = #selector(ButtonTarget.clicked(_:))
            buttonTargets[id] = target
            view = button

        case "v_stack", "h_stack":
            view = FlippedView()

        case "scroll":
            let scroll = NSScrollView()
            scroll.hasVerticalScroller = true
            scroll.hasHorizontalScroller = false
            scroll.autohidesScrollers = true
            let docView = FlippedView()
            scroll.documentView = docView
            scrollDocViews[id] = docView
            view = scroll

        case "textfield":
            let field = NSTextField()
            field.isEditable = true
            field.isBordered = true
            field.bezelStyle = .roundedBezel
            let delegate = TextFieldDelegate(viewId: id, backend: self)
            field.delegate = delegate
            textDelegates[id] = delegate
            view = field

        case "icon":
            let imageView = NSImageView()
            imageView.imageScaling = .scaleProportionallyUpOrDown
            imageView.contentTintColor = .labelColor
            view = imageView

        case "divider":
            let divider = NSView()
            divider.wantsLayer = true
            divider.layer?.backgroundColor = NSColor.separatorColor.cgColor
            view = divider

        default:
            view = FlippedView()
        }

        view.translatesAutoresizingMaskIntoConstraints = true
        views[id] = view
    }

    private func applySymbol(id: UInt64, imageView: NSImageView) {
        guard let name = iconSymbolNames[id],
              let img = NSImage(systemSymbolName: name, accessibilityDescription: nil) else { return }
        let pointSize = iconSymbolSizes[id] ?? 16
        let weight = iconSymbolWeights[id] ?? 400
        let fw = mapFontWeight(weight)
        let config = NSImage.SymbolConfiguration(pointSize: pointSize, weight: fw)
        imageView.image = img.withSymbolConfiguration(config)
    }

    private func applySymbolToButton(id: UInt64, button: NSButton) {
        guard let name = iconSymbolNames[id],
              let img = NSImage(systemSymbolName: name, accessibilityDescription: nil) else { return }
        let pointSize = iconSymbolSizes[id] ?? 16
        let weight = iconSymbolWeights[id] ?? 400
        let fw = mapFontWeight(weight)
        let config = NSImage.SymbolConfiguration(pointSize: pointSize, weight: fw)
        button.image = img.withSymbolConfiguration(config)
        button.title = ""
        button.imagePosition = .imageOnly
        button.isBordered = false
        button.bezelStyle = .inline
    }

    func removeView(id: UInt64) {
        guard let view = views.removeValue(forKey: id) else { return }
        view.removeFromSuperview()
        buttonTargets.removeValue(forKey: id)
        textDelegates.removeValue(forKey: id)
        scrollDocViews.removeValue(forKey: id)
        iconSymbolNames.removeValue(forKey: id)
        iconSymbolSizes.removeValue(forKey: id)
        iconSymbolWeights.removeValue(forKey: id)
    }

    // MARK: Properties

    func setProp(id: UInt64, key: String, value: IWPropValue) {
        guard let view = views[id] else { return }

        switch key {
        case "text":
            if let tf = view as? NSTextField {
                tf.stringValue = propString(value)
            }
        case "title":
            if let btn = view as? NSButton {
                btn.title = propString(value)
            }
        case "placeholder":
            if let tf = view as? NSTextField {
                tf.placeholderString = propString(value)
            }
        case "font_size":
            if let tf = view as? NSTextField {
                let newSize = CGFloat(propF64(value))
                let currentWeight = currentFontWeight(tf.font)
                let currentFamily = tf.font?.familyName ?? ""
                tf.font = makeFont(family: currentFamily, size: newSize, weight: currentWeight)
            } else if let iv = view as? NSImageView {
                iconSymbolSizes[id] = CGFloat(propF64(value))
                applySymbol(id: id, imageView: iv)
            } else if let btn = view as? NSButton, iconSymbolNames[id] != nil {
                iconSymbolSizes[id] = CGFloat(propF64(value))
                applySymbolToButton(id: id, button: btn)
            }
        case "font_weight":
            if let tf = view as? NSTextField {
                let currentSize = tf.font?.pointSize ?? NSFont.systemFontSize
                let currentFamily = tf.font?.familyName ?? ""
                let newWeight = UInt16(propF64(value))
                tf.font = makeFont(family: currentFamily, size: currentSize, weight: newWeight)
            } else if let iv = view as? NSImageView {
                iconSymbolWeights[id] = UInt16(propF64(value))
                applySymbol(id: id, imageView: iv)
            } else if let btn = view as? NSButton, iconSymbolNames[id] != nil {
                iconSymbolWeights[id] = UInt16(propF64(value))
                applySymbolToButton(id: id, button: btn)
            }
        case "font_family":
            if let tf = view as? NSTextField {
                let currentSize = tf.font?.pointSize ?? NSFont.systemFontSize
                let currentWeight = currentFontWeight(tf.font)
                let family = propString(value)
                tf.font = makeFont(family: family, size: currentSize, weight: currentWeight)
            }
        case "background_color":
            if value.tag == IWPropValueTag_Color {
                view.wantsLayer = true
                view.layer?.backgroundColor = nsColor(from: value.color_val).cgColor
            }
        case "text_color":
            if value.tag == IWPropValueTag_Color {
                if let tf = view as? NSTextField {
                    tf.textColor = nsColor(from: value.color_val)
                } else if let iv = view as? NSImageView {
                    iv.contentTintColor = nsColor(from: value.color_val)
                }
            }
        case "enabled":
            if let control = view as? NSControl {
                control.isEnabled = propBool(value)
            }
        case "opacity":
            view.alphaValue = CGFloat(propF64(value))
        case "corner_radius":
            view.wantsLayer = true
            view.layer?.cornerRadius = CGFloat(propF64(value))
        case "border_color":
            if value.tag == IWPropValueTag_Color {
                view.wantsLayer = true
                view.layer?.borderColor = nsColor(from: value.color_val).cgColor
            }
        case "border_width":
            view.wantsLayer = true
            view.layer?.borderWidth = CGFloat(propF64(value))
        case "button_style":
            if let btn = view as? NSButton {
                let style = propString(value)
                switch style {
                case "plain":
                    btn.isBordered = false
                    btn.bezelStyle = .inline
                case "inline":
                    btn.bezelStyle = .accessoryBarAction
                case "push":
                    btn.bezelStyle = .push
                default:
                    break
                }
            }
        case "symbol_name":
            let name = propString(value)
            iconSymbolNames[id] = name
            if let iv = view as? NSImageView {
                applySymbol(id: id, imageView: iv)
            } else if let btn = view as? NSButton {
                applySymbolToButton(id: id, button: btn)
            }
        case "clips_to_bounds":
            view.wantsLayer = true
            view.layer?.masksToBounds = propBool(value)
        default:
            break
        }
    }

    // MARK: Layout

    func setFrame(id: UInt64, x: Float, y: Float, w: Float, h: Float) {
        guard let view = views[id] else { return }
        view.frame = NSRect(
            x: CGFloat(x), y: CGFloat(y),
            width: CGFloat(w), height: CGFloat(h)
        )
    }

    func setContentSize(id: UInt64, w: Float, h: Float) {
        guard let docView = scrollDocViews[id] else { return }
        docView.frame = NSRect(x: 0, y: 0, width: CGFloat(w), height: CGFloat(h))
    }

    // MARK: Children

    func insertChild(parentId: UInt64, childId: UInt64, index: UInt32) {
        let parent: NSView
        if let docView = scrollDocViews[parentId] {
            parent = docView
        } else if let p = views[parentId] {
            parent = p
        } else {
            return
        }
        guard let child = views[childId] else { return }

        let idx = Int(index)
        if parent.subviews.isEmpty || idx >= parent.subviews.count {
            parent.addSubview(child)
        } else if idx == 0 {
            parent.addSubview(child, positioned: .below, relativeTo: parent.subviews.first)
        } else {
            parent.addSubview(child, positioned: .above, relativeTo: parent.subviews[idx - 1])
        }
    }

    func removeChild(parentId: UInt64, childId: UInt64) {
        guard let child = views[childId] else { return }
        child.removeFromSuperview()
    }

    func moveChild(parentId: UInt64, childId: UInt64, newIndex: UInt32) {
        guard let child = views[childId] else { return }
        child.removeFromSuperview()
        insertChild(parentId: parentId, childId: childId, index: newIndex)
    }

    // MARK: Text Measurement

    func measureText(text: String, fontFamily: String, fontSize: Float,
                     fontWeight: UInt16, maxWidth: Float) -> IWSize {
        let font = makeFont(family: fontFamily, size: CGFloat(fontSize), weight: fontWeight)
        let attrs: [NSAttributedString.Key: Any] = [.font: font]
        let constraint = CGSize(
            width: maxWidth > 0 ? CGFloat(maxWidth) : CGFloat.greatestFiniteMagnitude,
            height: CGFloat.greatestFiniteMagnitude
        )
        let rect = (text as NSString).boundingRect(
            with: constraint,
            options: [.usesLineFragmentOrigin, .usesFontLeading],
            attributes: attrs
        )
        return IWSize(width: Float(ceil(rect.width)) + 4, height: Float(ceil(rect.height)))
    }

    // MARK: Events

    func setEventCallback(cb: IWEventCallbackFn?, ctx: UnsafeMutableRawPointer?) {
        eventCallback = cb
        eventCallbackCtx = ctx
    }

    func fireEvent(viewId: UInt64, type: String, text: String? = nil,
                    width: Float? = nil, height: Float? = nil) {
        guard let cb = eventCallback, let ctx = eventCallbackCtx else { return }
        var json = "{\"view_id\":\(viewId),\"type\":\"\(type)\""
        if let text = text {
            var escaped = ""
            for scalar in text.unicodeScalars {
                switch scalar {
                case "\\": escaped += "\\\\"
                case "\"": escaped += "\\\""
                case "\n": escaped += "\\n"
                case "\r": escaped += "\\r"
                case "\t": escaped += "\\t"
                default:
                    if scalar.value < 0x20 {
                        escaped += String(format: "\\u%04x", scalar.value)
                    } else {
                        escaped += String(scalar)
                    }
                }
            }
            json += ",\"text\":\"\(escaped)\""
        }
        if let w = width { json += ",\"width\":\(w)" }
        if let h = height { json += ",\"height\":\(h)" }
        json += "}"
        json.withCString { cstr in
            cb(ctx, cstr)
        }
    }

    // MARK: Focus

    func makeFirstResponder(id: UInt64) {
        guard let view = views[id] else { return }
        window?.makeFirstResponder(view)
    }

    // MARK: Window

    func setWindowProp(key: String, value: IWPropValue) {
        switch key {
        case "title":
            let title = propString(value)
            pendingTitle = title
            window?.title = title
        case "width":
            pendingWidth = CGFloat(propF64(value))
            resizeWindow()
        case "height":
            pendingHeight = CGFloat(propF64(value))
            resizeWindow()
        default:
            break
        }
    }

    private func resizeWindow() {
        guard let w = window else { return }
        let newSize = NSSize(width: pendingWidth, height: pendingHeight)
        var frame = w.frame
        frame.origin.y += frame.size.height - newSize.height
        frame.size = newSize
        w.setFrame(frame, display: true)
    }

    // MARK: Lifecycle

    func runLoop() {
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)

        let menuBar = NSMenu()
        let appMenuItem = NSMenuItem()
        menuBar.addItem(appMenuItem)
        let appMenu = NSMenu()
        appMenu.addItem(withTitle: "Quit", action: #selector(NSApplication.terminate(_:)),
                        keyEquivalent: "q")
        appMenuItem.submenu = appMenu
        app.mainMenu = menuBar

        let rect = NSRect(x: 0, y: 0, width: pendingWidth, height: pendingHeight)
        let w = NSWindow(
            contentRect: rect,
            styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
            backing: .buffered, defer: false
        )
        w.title = pendingTitle
        w.titlebarAppearsTransparent = true
        w.titleVisibility = .hidden
        w.isMovableByWindowBackground = true
        w.center()
        w.backgroundColor = .clear

        let visualEffect = NSVisualEffectView(frame: NSRect(x: 0, y: 0,
                                                             width: pendingWidth, height: pendingHeight))
        visualEffect.material = .sidebar
        visualEffect.blendingMode = .behindWindow
        visualEffect.state = .active
        visualEffect.autoresizingMask = [.width, .height]

        let content = FlippedView(frame: NSRect(x: 0, y: 0,
                                                width: pendingWidth, height: pendingHeight))
        content.autoresizingMask = [.width, .height]

        visualEffect.addSubview(content)
        w.contentView = visualEffect

        let delegate = WindowDelegate()
        delegate.backend = self
        w.delegate = delegate
        windowDelegate = delegate
        window = w

        if let rootView = views[0] {
            content.addSubview(rootView)
            rootView.frame = content.bounds
            rootView.autoresizingMask = [.width, .height]
        }

        w.makeKeyAndOrderFront(nil)
        app.activate(ignoringOtherApps: true)
        app.run()
    }

    func stopLoop() {
        NSApp.stop(nil)
        let event = NSEvent.otherEvent(
            with: .applicationDefined, location: .zero,
            modifierFlags: [], timestamp: 0, windowNumber: 0,
            context: nil, subtype: 0, data1: 0, data2: 0
        )
        if let event = event {
            NSApp.postEvent(event, atStart: true)
        }
    }

    func wakeMainThread() {
        DispatchQueue.main.async { [weak self] in
            self?.fireEvent(viewId: 0, type: "wake")
        }
    }

    func destroy() {
        views.removeAll()
        buttonTargets.removeAll()
        textDelegates.removeAll()
        scrollDocViews.removeAll()
        iconSymbolNames.removeAll()
        iconSymbolSizes.removeAll()
        iconSymbolWeights.removeAll()
        window?.close()
        window = nil
    }

    // MARK: Helpers

    private func propString(_ v: IWPropValue) -> String {
        guard v.tag == IWPropValueTag_String, let ptr = v.string_val else { return "" }
        return String(cString: ptr)
    }

    private func propF64(_ v: IWPropValue) -> Double {
        return v.f64_val
    }

    private func propBool(_ v: IWPropValue) -> Bool {
        return v.bool_val
    }

    private func nsColor(from rgba: UInt32) -> NSColor {
        let r = CGFloat((rgba >> 24) & 0xFF) / 255.0
        let g = CGFloat((rgba >> 16) & 0xFF) / 255.0
        let b = CGFloat((rgba >> 8) & 0xFF) / 255.0
        let a = CGFloat(rgba & 0xFF) / 255.0
        return NSColor(red: r, green: g, blue: b, alpha: a)
    }

    private func makeFont(family: String, size: CGFloat, weight: UInt16) -> NSFont {
        let w = mapFontWeight(weight)
        if family.isEmpty || family == "system" {
            return NSFont.systemFont(ofSize: size, weight: w)
        }
        if let font = NSFont(name: family, size: size) {
            return font
        }
        return NSFont.systemFont(ofSize: size, weight: w)
    }

    private func currentFontWeight(_ font: NSFont?) -> UInt16 {
        guard let font = font else { return 400 }
        let traits = font.fontDescriptor.object(forKey: .traits) as? [NSFontDescriptor.TraitKey: Any]
        let w = traits?[.weight] as? CGFloat ?? 0.0
        if w <= -0.6 { return 100 }
        if w <= -0.3 { return 200 }
        if w <= -0.1 { return 300 }
        if w <= 0.1  { return 400 }
        if w <= 0.2  { return 500 }
        if w <= 0.3  { return 600 }
        if w <= 0.5  { return 700 }
        if w <= 0.7  { return 800 }
        return 900
    }

    private func mapFontWeight(_ weight: UInt16) -> NSFont.Weight {
        switch weight {
        case 0..<200:   return .ultraLight
        case 200..<300: return .thin
        case 300..<400: return .light
        case 400..<500: return .regular
        case 500..<600: return .medium
        case 600..<700: return .semibold
        case 700..<800: return .bold
        case 800..<900: return .heavy
        default:        return .black
        }
    }
}

// MARK: - C-ABI Functions (vtable implementations)

private func iwCreateView(_ ctx: UnsafeMutableRawPointer?, _ id: UInt64,
                           _ tag: UnsafePointer<CChar>?) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.createView(id: id, tag: tag.map { String(cString: $0) } ?? "")
}

private func iwRemoveView(_ ctx: UnsafeMutableRawPointer?, _ id: UInt64) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.removeView(id: id)
}

private func iwSetProp(_ ctx: UnsafeMutableRawPointer?, _ id: UInt64,
                        _ key: UnsafePointer<CChar>?, _ value: IWPropValue) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.setProp(id: id, key: key.map { String(cString: $0) } ?? "", value: value)
}

private func iwSetFrame(_ ctx: UnsafeMutableRawPointer?, _ id: UInt64,
                          _ x: Float, _ y: Float, _ w: Float, _ h: Float) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.setFrame(id: id, x: x, y: y, w: w, h: h)
}

private func iwInsertChild(_ ctx: UnsafeMutableRawPointer?, _ parent: UInt64,
                             _ child: UInt64, _ index: UInt32) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.insertChild(parentId: parent, childId: child, index: index)
}

private func iwRemoveChild(_ ctx: UnsafeMutableRawPointer?, _ parent: UInt64,
                             _ child: UInt64) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.removeChild(parentId: parent, childId: child)
}

private func iwMoveChild(_ ctx: UnsafeMutableRawPointer?, _ parent: UInt64,
                           _ child: UInt64, _ newIndex: UInt32) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.moveChild(parentId: parent, childId: child, newIndex: newIndex)
}

private func iwSetContentSize(_ ctx: UnsafeMutableRawPointer?, _ id: UInt64,
                                _ w: Float, _ h: Float) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.setContentSize(id: id, w: w, h: h)
}

private func iwMeasureText(_ ctx: UnsafeMutableRawPointer?,
                             _ text: UnsafePointer<CChar>?,
                             _ fontFamily: UnsafePointer<CChar>?,
                             _ fontSize: Float, _ fontWeight: UInt16,
                             _ maxWidth: Float) -> IWSize {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    return b.measureText(
        text: text.map { String(cString: $0) } ?? "",
        fontFamily: fontFamily.map { String(cString: $0) } ?? "",
        fontSize: fontSize, fontWeight: fontWeight, maxWidth: maxWidth
    )
}

private func iwSetEventCallback(_ ctx: UnsafeMutableRawPointer?,
                                  _ cb: IWEventCallbackFn?,
                                  _ cbCtx: UnsafeMutableRawPointer?) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.setEventCallback(cb: cb, ctx: cbCtx)
}

private func iwMakeFirstResponder(_ ctx: UnsafeMutableRawPointer?, _ id: UInt64) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.makeFirstResponder(id: id)
}

private func iwSetWindowProp(_ ctx: UnsafeMutableRawPointer?,
                               _ key: UnsafePointer<CChar>?, _ value: IWPropValue) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.setWindowProp(key: key.map { String(cString: $0) } ?? "", value: value)
}

private func iwRunLoop(_ ctx: UnsafeMutableRawPointer?) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.runLoop()
}

private func iwStopLoop(_ ctx: UnsafeMutableRawPointer?) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.stopLoop()
}

private func iwWakeMainThread(_ ctx: UnsafeMutableRawPointer?) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.wakeMainThread()
}

private func iwDestroy(_ ctx: UnsafeMutableRawPointer?) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.destroy()
    Unmanaged<IronwoodBackend>.fromOpaque(ctx!).release()
}

// MARK: - Entry Point

@_cdecl("iw_swift_create_backend")
func iwSwiftCreateBackend() -> IWBackendVTable {
    let backend = IronwoodBackend()
    let ctx = Unmanaged.passRetained(backend).toOpaque()

    return IWBackendVTable(
        ctx: ctx,
        create_view: iwCreateView,
        remove_view: iwRemoveView,
        set_prop: iwSetProp,
        set_frame: iwSetFrame,
        insert_child: iwInsertChild,
        remove_child: iwRemoveChild,
        move_child: iwMoveChild,
        set_content_size: iwSetContentSize,
        measure_text: iwMeasureText,
        set_event_callback: iwSetEventCallback,
        make_first_responder: iwMakeFirstResponder,
        set_window_prop: iwSetWindowProp,
        run_loop: iwRunLoop,
        stop_loop: iwStopLoop,
        wake_main_thread: iwWakeMainThread,
        destroy: iwDestroy
    )
}
