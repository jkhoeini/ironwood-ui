import AppKit
import Foundation

// MARK: - Flipped NSView (top-left origin, matching Taffy)

class FlippedView: NSView {
    override var isFlipped: Bool { true }
    var viewId: UInt64 = 0
    weak var backend: IronwoodBackend?

    override func mouseDown(with event: NSEvent) {
        let point = convert(event.locationInWindow, from: nil)
        if let hitView = super.hitTest(point), hitView !== self {
            super.mouseDown(with: event)
            return
        }
        if let backend = backend {
            backend.fireEvent(viewId: viewId, type: "click")
        } else {
            super.mouseDown(with: event)
        }
    }
}

class FlippedVisualEffectView: NSVisualEffectView {
    override var isFlipped: Bool { true }
    var viewId: UInt64 = 0
    weak var backend: IronwoodBackend?

    override func mouseDown(with event: NSEvent) {
        let point = convert(event.locationInWindow, from: nil)
        if let hitView = super.hitTest(point), hitView !== self {
            super.mouseDown(with: event)
            return
        }
        if let backend = backend {
            backend.fireEvent(viewId: viewId, type: "click")
        } else {
            super.mouseDown(with: event)
        }
    }
}

class ClickGestureTarget: NSObject {
    let viewId: UInt64
    weak var backend: IronwoodBackend?

    init(viewId: UInt64, backend: IronwoodBackend) {
        self.viewId = viewId
        self.backend = backend
    }

    @objc func handleClick(_ sender: Any?) {
        backend?.fireEvent(viewId: viewId, type: "click")
    }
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

class TextFieldDelegate: NSObject, NSTextFieldDelegate, NSSearchFieldDelegate {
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

class TextViewDelegate: NSObject, NSTextViewDelegate {
    let viewId: UInt64
    weak var backend: IronwoodBackend?

    init(viewId: UInt64, backend: IronwoodBackend) {
        self.viewId = viewId
        self.backend = backend
    }

    func textDidChange(_ notification: Notification) {
        guard let textView = notification.object as? NSTextView else { return }
        backend?.fireEvent(viewId: viewId, type: "text_change", text: textView.string)
    }
}

class SliderTarget: NSObject {
    let viewId: UInt64
    weak var backend: IronwoodBackend?

    init(viewId: UInt64, backend: IronwoodBackend) {
        self.viewId = viewId
        self.backend = backend
    }

    @objc func valueChanged(_ sender: Any?) {
        guard let slider = sender as? NSSlider else { return }
        backend?.fireEvent(viewId: viewId, type: "value_change", text: "\(slider.doubleValue)")
    }
}

class PopUpTarget: NSObject {
    let viewId: UInt64
    weak var backend: IronwoodBackend?

    init(viewId: UInt64, backend: IronwoodBackend) {
        self.viewId = viewId
        self.backend = backend
    }

    @objc func selectionChanged(_ sender: Any?) {
        guard let popUp = sender as? NSPopUpButton else { return }
        backend?.fireEvent(viewId: viewId, type: "value_change", text: "\(popUp.indexOfSelectedItem)")
    }
}

class SegmentedTarget: NSObject {
    let viewId: UInt64
    weak var backend: IronwoodBackend?

    init(viewId: UInt64, backend: IronwoodBackend) {
        self.viewId = viewId
        self.backend = backend
    }

    @objc func selectionChanged(_ sender: Any?) {
        guard let seg = sender as? NSSegmentedControl else { return }
        backend?.fireEvent(viewId: viewId, type: "value_change", text: "\(seg.selectedSegment)")
    }
}

class StepperTarget: NSObject {
    let viewId: UInt64
    weak var backend: IronwoodBackend?

    init(viewId: UInt64, backend: IronwoodBackend) {
        self.viewId = viewId
        self.backend = backend
    }

    @objc func valueChanged(_ sender: Any?) {
        guard let stepper = sender as? NSStepper else { return }
        backend?.fireEvent(viewId: viewId, type: "value_change", text: "\(stepper.doubleValue)")
    }
}

class ColorWellTarget: NSObject {
    let viewId: UInt64
    weak var backend: IronwoodBackend?

    init(viewId: UInt64, backend: IronwoodBackend) {
        self.viewId = viewId
        self.backend = backend
    }

    @objc func colorChanged(_ sender: Any?) {
        guard let well = sender as? NSColorWell else { return }
        let color = well.color.usingColorSpace(.sRGB) ?? well.color
        let r = UInt32(color.redComponent * 255) & 0xFF
        let g = UInt32(color.greenComponent * 255) & 0xFF
        let b = UInt32(color.blueComponent * 255) & 0xFF
        let a = UInt32(color.alphaComponent * 255) & 0xFF
        let rgba = (r << 24) | (g << 16) | (b << 8) | a
        backend?.fireEvent(viewId: viewId, type: "value_change", text: "\(rgba)")
    }
}

class DatePickerTarget: NSObject {
    let viewId: UInt64
    weak var backend: IronwoodBackend?

    init(viewId: UInt64, backend: IronwoodBackend) {
        self.viewId = viewId
        self.backend = backend
    }

    @objc func dateChanged(_ sender: Any?) {
        guard let picker = sender as? NSDatePicker else { return }
        let formatter = DateFormatter()
        formatter.dateFormat = "yyyy-MM-dd HH:mm:ss"
        let text = formatter.string(from: picker.dateValue)
        backend?.fireEvent(viewId: viewId, type: "text_change", text: text)
    }
}

class KeyEventView: FlippedView {
    override var acceptsFirstResponder: Bool { true }

    override func keyDown(with event: NSEvent) {
        guard let backend = backend else {
            super.keyDown(with: event)
            return
        }

        let key: String
        switch event.keyCode {
        case 48: key = "Tab"
        case 126: key = "Up"
        case 125: key = "Down"
        case 123: key = "Left"
        case 124: key = "Right"
        case 36: key = "Return"
        case 53: key = "Escape"
        case 51: key = "Backspace"
        case 117: key = "Delete"
        case 49: key = "Space"
        default:
            if let chars = event.charactersIgnoringModifiers, !chars.isEmpty {
                key = chars
            } else {
                super.keyDown(with: event)
                return
            }
        }

        var mods: [String] = []
        if event.modifierFlags.contains(.command) { mods.append("cmd") }
        if event.modifierFlags.contains(.control) { mods.append("ctrl") }
        if event.modifierFlags.contains(.option) { mods.append("alt") }
        if event.modifierFlags.contains(.shift) { mods.append("shift") }
        let modStr = mods.joined(separator: "+")

        backend.fireEvent(viewId: 0, type: "key_down", key: key, modifiers: modStr)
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

class SplitViewDelegate: NSObject, NSSplitViewDelegate {
    weak var backend: IronwoodBackend?

    func splitViewDidResizeSubviews(_ notification: Notification) {
        guard let backend = backend else { return }
        if let window = NSApp?.mainWindow {
            let size = window.contentView?.bounds.size ?? window.frame.size
            backend.fireEvent(viewId: 0, type: "resize",
                              width: Float(size.width), height: Float(size.height))
        }
    }
}

// MARK: - Backend

final class IronwoodBackend {
    var views: [UInt64: NSView] = [:]
    var buttonTargets: [UInt64: ButtonTarget] = [:]
    var textDelegates: [UInt64: TextFieldDelegate] = [:]
    var scrollDocViews: [UInt64: FlippedView] = [:]
    var splitDelegates: [UInt64: SplitViewDelegate] = [:]
    var badgeViewIds: Set<UInt64> = []
    var iconSymbolNames: [UInt64: String] = [:]
    var iconSymbolSizes: [UInt64: CGFloat] = [:]
    var iconSymbolWeights: [UInt64: UInt16] = [:]
    var textItalics: [UInt64: Bool] = [:]
    var textUnderlines: [UInt64: Bool] = [:]
    var textStrikethroughs: [UInt64: Bool] = [:]
    var textViewDelegates: [UInt64: TextViewDelegate] = [:]
    var sliderTargets: [UInt64: SliderTarget] = [:]
    var popUpTargets: [UInt64: PopUpTarget] = [:]
    var segmentedTargets: [UInt64: SegmentedTarget] = [:]
    var stepperTargets: [UInt64: StepperTarget] = [:]
    var datePickerTargets: [UInt64: DatePickerTarget] = [:]
    var colorWellTargets: [UInt64: ColorWellTarget] = [:]
    var clickGestureTargets: [UInt64: ClickGestureTarget] = [:]

    var window: NSWindow?
    var windowDelegate: WindowDelegate?
    var eventCallback: IWEventCallbackFn?
    var eventCallbackCtx: UnsafeMutableRawPointer?

    var pendingTitle: String = "Ironwood"
    var pendingWidth: CGFloat = 800
    var pendingHeight: CGFloat = 600
    var pendingMenuBar: String? = nil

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
            let clickTarget = ClickGestureTarget(viewId: id, backend: self)
            let gesture = NSClickGestureRecognizer(target: clickTarget, action: #selector(ClickGestureTarget.handleClick(_:)))
            label.addGestureRecognizer(gesture)
            clickGestureTargets[id] = clickTarget
            view = label

        case "button":
            let button = NSButton(title: "", target: nil, action: nil)
            button.bezelStyle = .push
            button.isBordered = true
            let target = ButtonTarget(viewId: id, backend: self)
            button.target = target
            button.action = #selector(ButtonTarget.clicked(_:))
            buttonTargets[id] = target
            view = button

        case "v_stack", "h_stack":
            view = FlippedView()

        case "glass":
            let glass = FlippedVisualEffectView()
            glass.material = .sidebar
            glass.blendingMode = .withinWindow
            glass.state = .active
            glass.wantsLayer = true
            view = glass

        case "scroll":
            let scroll = NSScrollView()
            scroll.hasVerticalScroller = true
            scroll.hasHorizontalScroller = false
            scroll.autohidesScrollers = true
            scroll.drawsBackground = false
            let docView = FlippedView()
            scroll.documentView = docView
            scrollDocViews[id] = docView
            view = scroll

        case "canvas":
            let scroll = NSScrollView()
            scroll.hasVerticalScroller = true
            scroll.hasHorizontalScroller = true
            scroll.autohidesScrollers = true
            scroll.drawsBackground = false
            scroll.allowsMagnification = true
            scroll.minMagnification = 0.25
            scroll.maxMagnification = 4.0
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

        case "textarea":
            let scrollView = NSScrollView()
            scrollView.hasVerticalScroller = true
            scrollView.hasHorizontalScroller = false
            scrollView.autohidesScrollers = true
            scrollView.borderType = .bezelBorder
            scrollView.drawsBackground = false

            let textView = NSTextView()
            textView.isEditable = true
            textView.isRichText = false
            textView.allowsUndo = true
            textView.font = NSFont.systemFont(ofSize: NSFont.systemFontSize)
            textView.textContainerInset = NSSize(width: 4, height: 4)
            textView.isVerticallyResizable = true
            textView.isHorizontallyResizable = false
            textView.autoresizingMask = [.width]
            textView.textContainer?.widthTracksTextView = true
            textView.drawsBackground = false

            let delegate = TextViewDelegate(viewId: id, backend: self)
            textView.delegate = delegate
            textViewDelegates[id] = delegate

            scrollView.documentView = textView
            view = scrollView

        case "checkbox":
            let button = NSButton(checkboxWithTitle: "", target: nil, action: nil)
            button.setButtonType(.switch)
            let target = ButtonTarget(viewId: id, backend: self)
            button.target = target
            button.action = #selector(ButtonTarget.clicked(_:))
            buttonTargets[id] = target
            view = button

        case "toggle":
            if #available(macOS 10.15, *) {
                let toggle = NSSwitch()
                let target = ButtonTarget(viewId: id, backend: self)
                toggle.target = target
                toggle.action = #selector(ButtonTarget.clicked(_:))
                buttonTargets[id] = target
                view = toggle
            } else {
                let button = NSButton(checkboxWithTitle: "", target: nil, action: nil)
                button.setButtonType(.switch)
                let target = ButtonTarget(viewId: id, backend: self)
                button.target = target
                button.action = #selector(ButtonTarget.clicked(_:))
                buttonTargets[id] = target
                view = button
            }

        case "image":
            let imageView = NSImageView()
            imageView.imageScaling = .scaleProportionallyUpOrDown
            view = imageView

        case "progress":
            let indicator = NSProgressIndicator()
            indicator.style = .bar
            indicator.minValue = 0
            indicator.maxValue = 100
            indicator.isIndeterminate = false
            view = indicator

        case "icon":
            let imageView = NSImageView()
            imageView.imageScaling = .scaleProportionallyUpOrDown
            imageView.contentTintColor = .labelColor
            view = imageView

        case "slider":
            let slider = NSSlider()
            slider.isContinuous = true
            let target = SliderTarget(viewId: id, backend: self)
            slider.target = target
            slider.action = #selector(SliderTarget.valueChanged(_:))
            sliderTargets[id] = target
            view = slider

        case "dropdown":
            let popUp = NSPopUpButton()
            popUp.isBordered = true
            let target = PopUpTarget(viewId: id, backend: self)
            popUp.target = target
            popUp.action = #selector(PopUpTarget.selectionChanged(_:))
            popUpTargets[id] = target
            view = popUp

        case "divider":
            let divider = NSView()
            divider.wantsLayer = true
            divider.layer?.backgroundColor = NSColor.separatorColor.cgColor
            view = divider

        case "segmented":
            let seg = NSSegmentedControl()
            seg.segmentStyle = .rounded
            seg.trackingMode = .selectOne
            let target = SegmentedTarget(viewId: id, backend: self)
            seg.target = target
            seg.action = #selector(SegmentedTarget.selectionChanged(_:))
            segmentedTargets[id] = target
            view = seg

        case "stepper":
            let stepper = NSStepper()
            stepper.valueWraps = false
            let target = StepperTarget(viewId: id, backend: self)
            stepper.target = target
            stepper.action = #selector(StepperTarget.valueChanged(_:))
            stepperTargets[id] = target
            view = stepper

        case "searchfield":
            let field = NSSearchField()
            field.isEditable = true
            field.focusRingType = .none
            let delegate = TextFieldDelegate(viewId: id, backend: self)
            field.delegate = delegate
            textDelegates[id] = delegate
            view = field

        case "datepicker":
            let picker = NSDatePicker()
            picker.datePickerStyle = .textFieldAndStepper
            picker.datePickerElements = [.yearMonthDay, .hourMinuteSecond]
            let target = DatePickerTarget(viewId: id, backend: self)
            picker.target = target
            picker.action = #selector(DatePickerTarget.dateChanged(_:))
            datePickerTargets[id] = target
            view = picker

        case "splitview":
            let split = NSSplitView()
            split.isVertical = true
            split.dividerStyle = .thin
            let delegate = SplitViewDelegate()
            delegate.backend = self
            split.delegate = delegate
            splitDelegates[id] = delegate
            view = split

        case "popover":
            view = FlippedView()

        case "colorpicker":
            let well = NSColorWell()
            well.color = .white
            let target = ColorWellTarget(viewId: id, backend: self)
            well.target = target
            well.action = #selector(ColorWellTarget.colorChanged(_:))
            colorWellTargets[id] = target
            view = well

        default:
            view = FlippedView()
        }

        view.translatesAutoresizingMaskIntoConstraints = true
        if let fv = view as? FlippedView {
            fv.viewId = id
            fv.backend = self
        } else if let gv = view as? FlippedVisualEffectView {
            gv.viewId = id
            gv.backend = self
        }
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
        textItalics.removeValue(forKey: id)
        textUnderlines.removeValue(forKey: id)
        textStrikethroughs.removeValue(forKey: id)
        textViewDelegates.removeValue(forKey: id)
        sliderTargets.removeValue(forKey: id)
        popUpTargets.removeValue(forKey: id)
        segmentedTargets.removeValue(forKey: id)
        stepperTargets.removeValue(forKey: id)
        datePickerTargets.removeValue(forKey: id)
        colorWellTargets.removeValue(forKey: id)
    }

    // MARK: Properties

    func setProp(id: UInt64, key: String, value: IWPropValue) {
        if key == "menu_bar" {
            pendingMenuBar = propString(value)
            return
        }
        guard let view = views[id] else { return }

        switch key {
        case "text":
            if let tf = view as? NSTextField {
                tf.stringValue = propString(value)
                applyDecorations(id: id, tf: tf)
            } else if let sv = view as? NSScrollView, let tv = sv.documentView as? NSTextView {
                let text = propString(value)
                if tv.string != text {
                    tv.string = text
                }
            }
        case "title":
            if let btn = view as? NSButton {
                btn.title = propString(value)
            }
        case "placeholder":
            if let tf = view as? NSTextField {
                tf.placeholderString = propString(value)
            } else if let sv = view as? NSScrollView, let tv = sv.documentView as? NSTextView {
                tv.setAccessibilityPlaceholderValue(propString(value))
            }
        case "font_size":
            if let tf = view as? NSTextField {
                let newSize = CGFloat(propF64(value))
                let currentWeight = currentFontWeight(tf.font)
                let currentFamily = tf.font?.familyName ?? ""
                tf.font = makeFont(family: currentFamily, size: newSize, weight: currentWeight)
            } else if let sv = view as? NSScrollView, let tv = sv.documentView as? NSTextView {
                let newSize = CGFloat(propF64(value))
                let currentWeight = currentFontWeight(tv.font)
                let currentFamily = tv.font?.familyName ?? ""
                tv.font = makeFont(family: currentFamily, size: newSize, weight: currentWeight)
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
            } else if let sv = view as? NSScrollView, let tv = sv.documentView as? NSTextView {
                let currentSize = tv.font?.pointSize ?? NSFont.systemFontSize
                let currentFamily = tv.font?.familyName ?? ""
                let newWeight = UInt16(propF64(value))
                tv.font = makeFont(family: currentFamily, size: currentSize, weight: newWeight)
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
        case "checked":
            if let btn = view as? NSButton {
                btn.state = propBool(value) ? .on : .off
            } else if #available(macOS 10.15, *), let toggle = view as? NSSwitch {
                toggle.state = propBool(value) ? .on : .off
            }
        case "horizontal_scroll":
            if let scroll = view as? NSScrollView {
                scroll.hasHorizontalScroller = propBool(value)
            }
        case "source":
            if let iv = view as? NSImageView {
                let name = propString(value)
                if let img = NSImage(systemSymbolName: name, accessibilityDescription: nil) {
                    iv.image = img
                } else if let img = NSImage(named: name) {
                    iv.image = img
                } else if let img = NSImage(contentsOfFile: name) {
                    iv.image = img
                }
            }
        case "image_data":
            if let iv = view as? NSImageView, value.tag == IWPropValueTag_Bytes {
                let data = Data(bytes: value.bytes_ptr, count: Int(value.bytes_len))
                iv.image = NSImage(data: data)
            }
        case "value":
            if let pi = view as? NSProgressIndicator {
                pi.doubleValue = propF64(value) * 100.0
            } else if let slider = view as? NSSlider {
                slider.doubleValue = propF64(value)
            } else if let stepper = view as? NSStepper {
                stepper.doubleValue = propF64(value)
            }
        case "indeterminate":
            if let pi = view as? NSProgressIndicator {
                let isIndeterminate = propBool(value)
                pi.isIndeterminate = isIndeterminate
                if isIndeterminate {
                    pi.startAnimation(nil)
                } else {
                    pi.stopAnimation(nil)
                }
            }
        case "min":
            if let slider = view as? NSSlider {
                slider.minValue = propF64(value)
            } else if let stepper = view as? NSStepper {
                stepper.minValue = propF64(value)
            }
        case "max":
            if let slider = view as? NSSlider {
                slider.maxValue = propF64(value)
            } else if let stepper = view as? NSStepper {
                stepper.maxValue = propF64(value)
            }
        case "step":
            if let stepper = view as? NSStepper {
                stepper.increment = propF64(value)
            }
        case "mode":
            if let picker = view as? NSDatePicker {
                let mode = propString(value)
                switch mode {
                case "date":
                    picker.datePickerElements = [.yearMonthDay]
                case "time":
                    picker.datePickerElements = [.hourMinuteSecond]
                case "datetime":
                    picker.datePickerElements = [.yearMonthDay, .hourMinuteSecond]
                default:
                    break
                }
            }
        case "options":
            if let popUp = view as? NSPopUpButton {
                popUp.removeAllItems()
                let items = propString(value).components(separatedBy: "\u{1F}")
                popUp.addItems(withTitles: items)
            } else if let seg = view as? NSSegmentedControl {
                let items = propString(value).components(separatedBy: "\u{1F}")
                seg.segmentCount = items.count
                for (i, title) in items.enumerated() {
                    seg.setLabel(title, forSegment: i)
                }
            }
        case "selected":
            if let popUp = view as? NSPopUpButton {
                let idx = Int(propF64(value))
                if idx >= 0 && idx < popUp.numberOfItems {
                    popUp.selectItem(at: idx)
                }
            } else if let seg = view as? NSSegmentedControl {
                let idx = Int(propF64(value))
                if idx >= 0 && idx < seg.segmentCount {
                    seg.selectedSegment = idx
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
        case "tooltip":
            view.toolTip = propString(value)
        case "badge":
            if propBool(value) {
                view.wantsLayer = true
                if let tf = view as? NSTextField {
                    tf.backgroundColor = .systemRed
                    tf.textColor = .white
                    tf.font = NSFont.systemFont(ofSize: 10, weight: .bold)
                    tf.alignment = .center
                    tf.isBordered = false
                    tf.drawsBackground = true
                    tf.layer?.cornerRadius = 8
                    tf.layer?.masksToBounds = true
                }
                badgeViewIds.insert(id)
            }
        case "color":
            if value.tag == IWPropValueTag_Color {
                if let well = view as? NSColorWell {
                    well.color = nsColor(from: value.color_val)
                }
            }
        case "clips_to_bounds":
            view.wantsLayer = true
            view.layer?.masksToBounds = propBool(value)
        case "italic":
            if let tf = view as? NSTextField {
                textItalics[id] = propBool(value)
                if let font = tf.font {
                    let mgr = NSFontManager.shared
                    if propBool(value) {
                        tf.font = mgr.convert(font, toHaveTrait: .italicFontMask)
                    } else {
                        tf.font = mgr.convert(font, toNotHaveTrait: .italicFontMask)
                    }
                }
            }
        case "underline":
            textUnderlines[id] = propBool(value)
            if let tf = view as? NSTextField {
                applyDecorations(id: id, tf: tf)
            }
        case "strikethrough":
            textStrikethroughs[id] = propBool(value)
            if let tf = view as? NSTextField {
                applyDecorations(id: id, tf: tf)
            }
        default:
            break
        }
    }

    // MARK: Layout

    func setFrame(id: UInt64, x: Float, y: Float, w: Float, h: Float) {
        guard let view = views[id] else { return }

        if badgeViewIds.contains(id), let parent = view.superview {
            let badgeW: CGFloat = max(CGFloat(w), 18)
            let badgeH: CGFloat = max(CGFloat(h), 18)
            if let sibling = parent.subviews.first, sibling !== view {
                let sibFrame = sibling.frame
                view.frame = NSRect(
                    x: sibFrame.maxX - badgeW / 2,
                    y: sibFrame.minY - badgeH / 3,
                    width: badgeW, height: badgeH
                )
            } else {
                view.frame = NSRect(x: CGFloat(x), y: CGFloat(y), width: badgeW, height: badgeH)
            }
            return
        }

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

        if let split = parent as? NSSplitView {
            child.wantsLayer = true
            child.layer?.masksToBounds = true
            split.addSubview(child)
            return
        }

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

    // MARK: Animation

    func animateProp(id: UInt64, key: String, value: IWPropValue,
                     durationMs: UInt32, easing: String) {
        guard let view = views[id] else { return }
        let duration = TimeInterval(durationMs) / 1000.0

        NSAnimationContext.runAnimationGroup({ context in
            context.duration = duration
            context.allowsImplicitAnimation = true

            switch easing {
            case "linear":
                context.timingFunction = CAMediaTimingFunction(name: .linear)
            case "easeIn":
                context.timingFunction = CAMediaTimingFunction(name: .easeIn)
            case "easeOut":
                context.timingFunction = CAMediaTimingFunction(name: .easeOut)
            case "easeInOut":
                context.timingFunction = CAMediaTimingFunction(name: .default)
            default:
                context.timingFunction = CAMediaTimingFunction(name: .default)
            }

            switch key {
            case "opacity":
                view.animator().alphaValue = CGFloat(propF64(value))
            case "background_color":
                if value.tag == IWPropValueTag_Color {
                    view.wantsLayer = true
                    view.animator().layer?.backgroundColor = nsColor(from: value.color_val).cgColor
                }
            default:
                self.setProp(id: id, key: key, value: value)
            }
        })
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
                    width: Float? = nil, height: Float? = nil,
                    key: String? = nil, modifiers: String? = nil) {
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
        if let k = key { json += ",\"key\":\"\(k)\"" }
        if let m = modifiers { json += ",\"modifiers\":\"\(m)\"" }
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

    private func applyMenuBar(_ combined: String) {
        guard let mainMenu = NSApp.mainMenu else { return }
        while mainMenu.items.count > 1 {
            mainMenu.removeItem(at: mainMenu.items.count - 1)
        }
        let menuSpecs = combined.components(separatedBy: "\u{1E}")
        for spec in menuSpecs {
            let parts = spec.components(separatedBy: "\u{1F}")
            guard parts.count >= 2 else { continue }
            let menuTitle = parts[0]
            let itemNames = Array(parts[1...])

            let menu = NSMenu(title: menuTitle)
            for itemName in itemNames {
                let menuItem = NSMenuItem(title: itemName, action: nil, keyEquivalent: "")
                menu.addItem(menuItem)
            }
            let menuBarItem = NSMenuItem()
            menuBarItem.submenu = menu
            mainMenu.addItem(menuBarItem)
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

        if let pending = pendingMenuBar {
            applyMenuBar(pending)
            pendingMenuBar = nil
        }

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

        let content = KeyEventView(frame: NSRect(x: 0, y: 0,
                                                width: pendingWidth, height: pendingHeight))
        content.autoresizingMask = [.width, .height]
        content.backend = self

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
        w.makeFirstResponder(content)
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
        textItalics.removeAll()
        textUnderlines.removeAll()
        textStrikethroughs.removeAll()
        textViewDelegates.removeAll()
        sliderTargets.removeAll()
        popUpTargets.removeAll()
        segmentedTargets.removeAll()
        stepperTargets.removeAll()
        datePickerTargets.removeAll()
        colorWellTargets.removeAll()
        window?.close()
        window = nil
    }

    // MARK: Helpers

    private func applyDecorations(id: UInt64, tf: NSTextField) {
        let hasUnderline = textUnderlines[id] == true
        let hasStrikethrough = textStrikethroughs[id] == true
        guard hasUnderline || hasStrikethrough else { return }
        let text = tf.stringValue
        guard !text.isEmpty else { return }
        let attrs = NSMutableAttributedString(string: text)
        let range = NSRange(location: 0, length: (text as NSString).length)
        if let font = tf.font {
            attrs.addAttribute(.font, value: font, range: range)
        }
        if let color = tf.textColor {
            attrs.addAttribute(.foregroundColor, value: color, range: range)
        }
        if hasUnderline {
            attrs.addAttribute(.underlineStyle, value: NSUnderlineStyle.single.rawValue, range: range)
        }
        if hasStrikethrough {
            attrs.addAttribute(.strikethroughStyle, value: NSUnderlineStyle.single.rawValue, range: range)
        }
        tf.attributedStringValue = attrs
    }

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
        if family.isEmpty || family == "system" || family.hasPrefix(".") {
            return NSFont.systemFont(ofSize: size, weight: w)
        }
        if family == "monospace" {
            return NSFont.monospacedSystemFont(ofSize: size, weight: w)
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

private func iwAnimateProp(_ ctx: UnsafeMutableRawPointer?, _ id: UInt64,
                            _ key: UnsafePointer<CChar>?, _ value: IWPropValue,
                            _ durationMs: UInt32, _ easing: UnsafePointer<CChar>?) {
    let b = Unmanaged<IronwoodBackend>.fromOpaque(ctx!).takeUnretainedValue()
    b.animateProp(
        id: id,
        key: key.map { String(cString: $0) } ?? "",
        value: value,
        durationMs: durationMs,
        easing: easing.map { String(cString: $0) } ?? "easeInOut"
    )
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
        destroy: iwDestroy,
        animate_prop: iwAnimateProp
    )
}
