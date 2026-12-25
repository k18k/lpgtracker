import UIKit
import UniformTypeIdentifiers

/// The app's folders and one the owner chooses, for `Documents` in src/data/native.rs.
@objc(Documents)
final class Documents: NSObject, UIDocumentPickerDelegate {
    /// The open question for a folder.
    private var picking: UxideCall?

    @objc func places(_ call: UxideCall) {
        func path(_ folder: FileManager.SearchPathDirectory) -> String {
            FileManager.default.urls(for: folder, in: .userDomainMask)[0].path
        }
        call.reply(["documents": path(.documentDirectory), "databases": path(.applicationSupportDirectory)])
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
