import LocalAuthentication
import UIKit

/// See src/ui/device.rs.
@objc(Device)
final class Device: NSObject {
    @objc func knowsOwner(_ call: UxideCall) {
        call.reply(LAContext().canEvaluatePolicy(.deviceOwnerAuthentication, error: nil))
    }

    @objc func unlock(_ call: UxideCall) {
        LAContext().evaluatePolicy(.deviceOwnerAuthentication, localizedReason: call.string("reason")) { known, _ in
            call.reply(known)
        }
    }

    @objc func lessMotion(_ call: UxideCall) {
        call.reply(UIAccessibility.isReduceMotionEnabled)
    }
}
