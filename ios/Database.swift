import Foundation
import SQLite3

/// The system's SQLite, for `Database` in src/data/native.rs. The SQL comes from Rust.
@objc(Database)
final class Database: NSObject {
    /// One value in the JSON that Rust sends and gets.
    enum Value: Codable {
        case null, integer(Int64), real(Double), text(String)

        init(from decoder: Decoder) throws {
            let value = try decoder.singleValueContainer()
            if value.decodeNil() {
                self = .null
            } else if let integer = try? value.decode(Int64.self) {
                self = .integer(integer)
            } else if let real = try? value.decode(Double.self) {
                self = .real(real)
            } else {
                self = .text(try value.decode(String.self))
            }
        }

        func encode(to encoder: Encoder) throws {
            var value = encoder.singleValueContainer()
            switch self {
            case .null: try value.encodeNil()
            case .integer(let integer): try value.encode(integer)
            case .real(let real): try value.encode(real)
            case .text(let text): try value.encode(text)
            }
        }
    }

    struct Step: Decodable {
        let sql: String
        let args: [Value]
    }

    struct Request: Decodable {
        let file: String
        let steps: [Step]
    }

    struct Failure: Error {
        let message: String
    }

    private var open: [String: OpaquePointer] = [:]

    @objc func run(_ call: UxideCall) {
        do {
            let request = try call.decode(Request.self)
            let database = try connection(request.file)
            try execute("BEGIN IMMEDIATE", on: database)
            do {
                let tables = try request.steps.map { try run($0, on: database) }
                try execute("COMMIT", on: database)
                call.reply(tables)
            } catch {
                try? execute("ROLLBACK", on: database)
                throw error
            }
        } catch let failure as Failure {
            call.fail(failure.message)
        } catch {
            call.fail(error.localizedDescription)
        }
    }

    private func connection(_ file: String) throws -> OpaquePointer {
        if let database = open[file] { return database }
        let folder = Documents.folder.appendingPathComponent("SQLite", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        var database: OpaquePointer?
        guard sqlite3_open(folder.appendingPathComponent(file).path, &database) == SQLITE_OK, let database else {
            defer { sqlite3_close(database) }
            throw Failure(message: "Nie można otworzyć bazy: \(String(cString: sqlite3_errmsg(database)))")
        }
        // A rollback journal instead of WAL: the one file then always holds every
        // saved entry, so sharing just that file is a complete backup.
        try execute("PRAGMA journal_mode = DELETE", on: database)
        open[file] = database
        return database
    }

    private func execute(_ sql: String, on database: OpaquePointer) throws {
        guard sqlite3_exec(database, sql, nil, nil, nil) == SQLITE_OK else { throw problem(database) }
    }

    private func run(_ step: Step, on database: OpaquePointer) throws -> [[Value]] {
        var statement: OpaquePointer?
        guard sqlite3_prepare_v2(database, step.sql, -1, &statement, nil) == SQLITE_OK else { throw problem(database) }
        defer { sqlite3_finalize(statement) }
        // Tells SQLite to copy the text before this call returns.
        let copy = unsafeBitCast(-1, to: sqlite3_destructor_type.self)
        for (index, value) in step.args.enumerated() {
            let position = Int32(index + 1)
            let result = switch value {
            case .null: sqlite3_bind_null(statement, position)
            case .integer(let integer): sqlite3_bind_int64(statement, position, integer)
            case .real(let real): sqlite3_bind_double(statement, position, real)
            case .text(let text): sqlite3_bind_text(statement, position, text, -1, copy)
            }
            guard result == SQLITE_OK else { throw problem(database) }
        }
        var rows: [[Value]] = []
        while true {
            switch sqlite3_step(statement) {
            case SQLITE_DONE: return rows
            case SQLITE_ROW: rows.append((0..<sqlite3_column_count(statement)).map { column(statement, $0) })
            default: throw problem(database)
            }
        }
    }

    private func column(_ statement: OpaquePointer?, _ index: Int32) -> Value {
        switch sqlite3_column_type(statement, index) {
        case SQLITE_INTEGER: .integer(sqlite3_column_int64(statement, index))
        case SQLITE_FLOAT: .real(sqlite3_column_double(statement, index))
        case SQLITE_NULL: .null
        default: .text(sqlite3_column_text(statement, index).map { String(cString: $0) } ?? "")
        }
    }

    private func problem(_ database: OpaquePointer) -> Failure {
        Failure(message: String(cString: sqlite3_errmsg(database)))
    }
}
