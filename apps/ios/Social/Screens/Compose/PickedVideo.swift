import AVFoundation
import CoreTransferable
import UIKit
import UniformTypeIdentifiers

struct MovieFile: Transferable {
    let url: URL

    static var transferRepresentation: some TransferRepresentation {
        FileRepresentation(contentType: .movie) { SentTransferredFile($0.url) } importing: { received in
            let copy = FileManager.default.temporaryDirectory
                .appending(path: "\(UUID().uuidString).\(received.file.pathExtension)")
            try FileManager.default.copyItem(at: received.file, to: copy)
            return MovieFile(url: copy)
        }
    }
}

struct PickedVideo {
    static let maxBytes = 60 * 1024 * 1024

    let url: URL
    let file: MediaFile
    let cover: PickedPhoto

    static func load(_ movie: MovieFile, origin: PostOrigin) async -> PickedVideo? {
        guard let data = try? Data(contentsOf: movie.url), data.count <= maxBytes,
              let frame = await firstFrame(of: movie.url),
              let cover = PickedPhoto(image: frame, origin: origin) else { return nil }
        let mime = movie.url.pathExtension.lowercased() == "mp4" ? "video/mp4" : "video/quicktime"
        return PickedVideo(url: movie.url, file: MediaFile(data: data, mime: mime, origin: origin), cover: cover)
    }

    static func firstFrame(of url: URL) async -> UIImage? {
        let generator = AVAssetImageGenerator(asset: AVURLAsset(url: url))
        generator.appliesPreferredTrackTransform = true
        let time = CMTime(seconds: 0.3, preferredTimescale: 600)
        guard let (image, _) = try? await generator.image(at: time) else { return nil }
        return UIImage(cgImage: image)
    }
}
