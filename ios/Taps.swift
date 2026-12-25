import UIKit

/// Lets taps through the containers inside a tappable container.
///
/// Uxide catches the taps of a container with `on_click` by a button under its content,
/// but a `View` or a `Row` in that content takes the touch and the button never gets it.
/// A stack view has no use for touches itself. Remove this once
/// Uxide does the same: https://github.com/k18k/uxide/issues/4
extension UIStackView {
    open override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        let hit = super.hitTest(point, with: event)
        return hit === self ? nil : hit
    }
}
