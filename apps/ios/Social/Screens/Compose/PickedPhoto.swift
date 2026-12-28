import UIKit

struct PickedPhoto {
    private static let maxSide: CGFloat = 2048
    private static let quality: CGFloat = 0.82
    private static let avatarSide: CGFloat = 512

    let image: UIImage
    let file: MediaFile

    init?(data: Data, origin: PostOrigin) {
        guard let image = UIImage(data: data) else { return nil }
        self.init(image: image, origin: origin)
    }

    init?(image: UIImage, origin: PostOrigin) {
        let resized = Self.resized(image)
        guard let jpeg = resized.jpegData(compressionQuality: Self.quality) else { return nil }
        self.image = resized
        file = MediaFile(data: jpeg, mime: "image/jpeg", origin: origin)
    }

    static func avatar(data: Data) -> PickedPhoto? {
        guard let image = UIImage(data: data) else { return nil }
        let side = min(image.size.width, image.size.height)
        let target = CGSize(width: avatarSide, height: avatarSide)
        let scale = avatarSide / side
        let drawn = CGSize(width: image.size.width * scale, height: image.size.height * scale)
        let origin = CGPoint(x: (avatarSide - drawn.width) / 2, y: (avatarSide - drawn.height) / 2)
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        let square = UIGraphicsImageRenderer(size: target, format: format).image { _ in
            image.draw(in: CGRect(origin: origin, size: drawn))
        }
        return PickedPhoto(image: square, origin: .imported)
    }

    private static func resized(_ image: UIImage) -> UIImage {
        let side = max(image.size.width, image.size.height)
        let scale = min(1, maxSide / side)
        let size = CGSize(width: image.size.width * scale, height: image.size.height * scale)
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        return UIGraphicsImageRenderer(size: size, format: format).image { _ in
            image.draw(in: CGRect(origin: .zero, size: size))
        }
    }
}
