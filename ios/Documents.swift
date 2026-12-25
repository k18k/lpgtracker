import UIKit
import UniformTypeIdentifiers

/// Files the owner can take out of the app, for `Documents` in src/data/native.rs.
@objc(Documents)
final class Documents: NSObject, UIDocumentPickerDelegate {
    static let folder = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]

    /// The open question for a folder.
    private var picking: UxideCall?

    @objc func store(_ call: UxideCall) {
        answer(call) {
            let file = Self.folder.appendingPathComponent(call.string("path"))
            try FileManager.default.createDirectory(
                at: file.deletingLastPathComponent(), withIntermediateDirectories: true
            )
            try Data(call.string("text").utf8).write(to: file, options: .atomic)
        }
    }

    @objc func shareStored(_ call: UxideCall) {
        let file = Self.folder.appendingPathComponent(call.string("path"))
        guard FileManager.default.fileExists(atPath: file.path) else { return call.reply(false) }
        share(file, call)
        call.reply(true)
    }

    @objc func shareText(_ call: UxideCall) {
        answer(call) {
            let file = FileManager.default.temporaryDirectory.appendingPathComponent(call.string("name"))
            try Data(call.string("text").utf8).write(to: file, options: .atomic)
            self.share(file, call)
        }
    }

    private func share(_ file: URL, _ call: UxideCall) {
        guard let controller = call.controller else { return }
        let sheet = UIActivityViewController(activityItems: [file], applicationActivities: nil)
        // An iPad shows it as a bubble that needs a place to point at.
        sheet.popoverPresentationController?.sourceView = controller.view
        sheet.popoverPresentationController?.sourceRect = CGRect(
            x: controller.view.bounds.midX, y: controller.view.bounds.midY, width: 1, height: 1
        )
        controller.present(sheet, animated: true)
    }

    // MARK: A folder outside the app

    @objc func pickFolder(_ call: UxideCall) {
        picking?.reply(nil as String?)
        picking = call
        let picker = UIDocumentPickerViewController(forOpeningContentTypes: [.folder])
        picker.delegate = self
        call.controller?.present(picker, animated: true)
    }

    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        guard let call = picking else { return }
        picking = nil
        guard let folder = urls.first else { return call.reply(nil as String?) }
        do {
            let allowed = folder.startAccessingSecurityScopedResource()
            defer { if allowed { folder.stopAccessingSecurityScopedResource() } }
            // A bookmark is how iOS keeps the right to a folder between starts.
            let name = folder.lastPathComponent.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? ""
            call.reply("bookmark:\(name):\(try folder.bookmarkData().base64EncodedString())")
        } catch {
            call.fail(error.localizedDescription)
        }
    }

    func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) {
        picking?.reply(nil as String?)
        picking = nil
    }

    @objc func folderName(_ call: UxideCall) {
        let parts = call.string("folder").split(separator: ":")
        call.reply(parts.count == 3 ? String(parts[1]).removingPercentEncoding ?? "" : "")
    }

    @objc func writeToFolder(_ call: UxideCall) {
        answer(call) {
            let parts = call.string("folder").split(separator: ":")
            var stale = false
            guard parts.count == 3, let bookmark = Data(base64Encoded: String(parts[2])) else {
                throw CocoaError(.fileNoSuchFile)
            }
            let folder = try URL(resolvingBookmarkData: bookmark, bookmarkDataIsStale: &stale)
            let allowed = folder.startAccessingSecurityScopedResource()
            defer { if allowed { folder.stopAccessingSecurityScopedResource() } }
            try Data(call.string("text").utf8).write(to: folder.appendingPathComponent(call.string("name")))
        }
    }

    private func answer(_ call: UxideCall, _ work: () throws -> Void) {
        do {
            try work()
            call.reply()
        } catch {
            call.fail(error.localizedDescription)
        }
    }
}
