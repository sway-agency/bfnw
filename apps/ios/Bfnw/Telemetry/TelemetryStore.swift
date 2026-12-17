import Foundation

@MainActor
final class TelemetryStore {
    private static let offsetKey = "telemetry.flushedOffset"
    private static let rotateBytes: UInt64 = 8 * 1024 * 1024

    private let directory: URL
    private let pending: URL
    private let encoder = JSONEncoder.snakeCase

    init() {
        directory = URL.applicationSupportDirectory.appending(path: "telemetry", directoryHint: .isDirectory)
        pending = directory.appending(path: "pending.jsonl")
        try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    }

    var archiveDirectory: URL { directory }

    func append(_ event: TelemetryEvent) {
        guard var line = try? encoder.encode(event) else { return }
        line.append(0x0A)
        if let handle = try? FileHandle(forWritingTo: pending) {
            _ = try? handle.seekToEnd()
            try? handle.write(contentsOf: line)
            try? handle.close()
        } else {
            try? line.write(to: pending)
        }
    }

    func unsent(limit: Int) -> (events: [TelemetryEvent], endOffset: UInt64) {
        let start = flushedOffset
        guard let handle = try? FileHandle(forReadingFrom: pending) else { return ([], start) }
        defer { try? handle.close() }
        try? handle.seek(toOffset: start)
        guard let data = try? handle.readToEnd() else { return ([], start) }
        var events: [TelemetryEvent] = []
        var consumed = 0
        for line in data.split(separator: 0x0A, omittingEmptySubsequences: false).dropLast() {
            guard events.count < limit else { break }
            consumed += line.count + 1
            if let event = try? JSONDecoder.snakeCase.decode(TelemetryEvent.self, from: Data(line)) {
                events.append(event)
            }
        }
        return (events, start + UInt64(consumed))
    }

    func markSent(upTo offset: UInt64) {
        flushedOffset = offset
        rotateIfDone()
    }

    var pendingBytes: UInt64 {
        let size = (try? FileManager.default.attributesOfItem(atPath: pending.path())[.size] as? UInt64) ?? 0
        return size > flushedOffset ? size - flushedOffset : 0
    }

    private var flushedOffset: UInt64 {
        get { UInt64(UserDefaults.standard.integer(forKey: Self.offsetKey)) }
        set { UserDefaults.standard.set(Int(newValue), forKey: Self.offsetKey) }
    }

    private func rotateIfDone() {
        let size = (try? FileManager.default.attributesOfItem(atPath: pending.path())[.size] as? UInt64) ?? 0
        guard size >= Self.rotateBytes, flushedOffset >= size else { return }
        let archive = directory.appending(path: "sent-\(Clock.nowMs).jsonl")
        guard (try? FileManager.default.moveItem(at: pending, to: archive)) != nil else { return }
        flushedOffset = 0
    }
}
