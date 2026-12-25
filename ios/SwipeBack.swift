import UIKit

/// The app draws its own title bars, and UIKit turns the swipe from the edge off
/// together with its bar. This turns the swipe on again until Uxide does:
/// https://github.com/k18k/uxide/issues/9
extension UINavigationController: @retroactive UIGestureRecognizerDelegate {
    override open func viewDidLoad() {
        super.viewDidLoad()
        interactivePopGestureRecognizer?.delegate = self
    }

    public func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
        viewControllers.count > 1
    }
}
