import UIKit

/// Questions in the system's dialogs, for `Dialogs` in src/data/native.rs.
@objc(Dialogs)
final class Dialogs: NSObject {
    /// Shows a dialog in the app's own light or dark look, which can differ from the phone's.
    private func present(_ shown: UIViewController, _ call: UxideCall) {
        guard let controller = call.controller else { return }
        shown.overrideUserInterfaceStyle = controller.children.first?.overrideUserInterfaceStyle ?? .unspecified
        controller.present(shown, animated: true)
    }

    @objc func confirm(_ call: UxideCall) {
        let alert = UIAlertController(
            title: call.string("title"), message: call.string("message"), preferredStyle: .alert
        )
        alert.addAction(UIAlertAction(title: "Anuluj", style: .cancel) { _ in call.reply(false) })
        alert.addAction(UIAlertAction(title: call.string("action"), style: .destructive) { _ in call.reply(true) })
        present(alert, call)
    }

    @objc func pickMoment(_ call: UxideCall) {
        let time = call.bool("time")
        let picker = MomentPicker(Date(timeIntervalSince1970: call.double("at") / 1000), time: time) { picked in
            call.reply(picked.map { Int64(($0.timeIntervalSince1970 * 1000).rounded()) })
        }
        let sheet = UINavigationController(rootViewController: picker)
        sheet.sheetPresentationController?.detents = time ? [.medium()] : [.medium(), .large()]
        sheet.presentationController?.delegate = picker
        present(sheet, call)
    }
}

/// A calendar or a clock in a sheet, with buttons to accept and to cancel.
private final class MomentPicker: UIViewController, UIAdaptivePresentationControllerDelegate {
    private let picker = UIDatePicker()
    private let done: (Date?) -> Void

    init(_ date: Date, time: Bool, done: @escaping (Date?) -> Void) {
        self.done = done
        super.init(nibName: nil, bundle: nil)
        title = time ? "Godzina" : "Data"
        picker.date = date
        picker.datePickerMode = time ? .time : .date
        picker.preferredDatePickerStyle = time ? .wheels : .inline
        picker.locale = Locale(identifier: "pl_PL")
    }

    required init?(coder: NSCoder) { fatalError("MomentPicker is created in code") }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        navigationItem.leftBarButtonItem = UIBarButtonItem(
            title: "Anuluj", primaryAction: UIAction(title: "Anuluj") { [weak self] _ in self?.finish(nil) }
        )
        navigationItem.rightBarButtonItem = UIBarButtonItem(
            title: "Gotowe", primaryAction: UIAction(title: "Gotowe") { [weak self] _ in self?.finish(self?.picker.date) }
        )
        picker.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(picker)
        NSLayoutConstraint.activate([
            picker.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor, constant: 8),
            picker.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            picker.widthAnchor.constraint(lessThanOrEqualTo: view.widthAnchor, constant: -32),
        ])
    }

    private func finish(_ date: Date?) {
        dismiss(animated: true)
        done(date)
    }

    /// Swiped down: nothing changes.
    func presentationControllerDidDismiss(_ presentationController: UIPresentationController) { done(nil) }
}
