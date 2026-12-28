import UIKit

struct VerifiedFile {
    private static let pngMagic = Data([0x89, 0x50, 0x4E, 0x47])
    private static let jpegMagic = Data([0xFF, 0xD8, 0xFF])

    let data: Data
    let mime: String
    let preview: UIImage?
    var isVideo: Bool { mime.hasPrefix("video/") }

    static func photo(_ data: Data) -> VerifiedFile? {
        let image = UIImage(data: data)
        if data.starts(with: pngMagic) { return VerifiedFile(data: data, mime: "image/png", preview: image) }
        if data.starts(with: jpegMagic) { return VerifiedFile(data: data, mime: "image/jpeg", preview: image) }
        guard let image, let jpeg = image.jpegData(compressionQuality: 0.9) else { return nil }
        return VerifiedFile(data: jpeg, mime: "image/jpeg", preview: image)
    }

    static func video(_ movie: MovieFile) async -> VerifiedFile? {
        guard let data = try? Data(contentsOf: movie.url), data.count <= PickedVideo.maxBytes else { return nil }
        let mime = movie.url.pathExtension.lowercased() == "mp4" ? "video/mp4" : "video/quicktime"
        return VerifiedFile(data: data, mime: mime, preview: await PickedVideo.firstFrame(of: movie.url))
    }

    static func text(_ text: String) -> VerifiedFile? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? nil : VerifiedFile(data: Data(trimmed.utf8), mime: "text/plain", preview: nil)
    }
}
