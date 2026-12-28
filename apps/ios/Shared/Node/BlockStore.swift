import Foundation

@MainActor
final class BlockStore {
    private let file = URL.applicationSupportDirectory.appending(path: "chain.blocks")

    init() {
        try? FileManager.default.createDirectory(at: .applicationSupportDirectory, withIntermediateDirectories: true)
    }

    func append(_ block: Data) {
        var record = withUnsafeBytes(of: UInt32(block.count).bigEndian) { Data($0) }
        record.append(block)
        if let handle = try? FileHandle(forWritingTo: file) {
            _ = try? handle.seekToEnd()
            try? handle.write(contentsOf: record)
            try? handle.close()
        } else {
            try? record.write(to: file)
        }
    }

    func loadAll() -> [Data] {
        guard let data = try? Data(contentsOf: file) else { return [] }
        var blocks: [Data] = []
        var index = data.startIndex
        while data.distance(from: index, to: data.endIndex) >= 4 {
            let length = data[index..<index + 4].reduce(0) { $0 << 8 | Int($1) }
            let start = index + 4
            guard data.distance(from: start, to: data.endIndex) >= length else { break }
            blocks.append(data[start..<start + length])
            index = start + length
        }
        return blocks
    }

    func reset() {
        try? FileManager.default.removeItem(at: file)
    }

    var sizeBytes: Int {
        (try? FileManager.default.attributesOfItem(atPath: file.path(percentEncoded: false))[.size] as? Int) ?? 0
    }
}
