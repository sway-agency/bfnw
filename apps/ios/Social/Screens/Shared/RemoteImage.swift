import SwiftUI

struct RemoteImage: View {
    @Environment(SocialService.self) private var social
    @State private var image: UIImage?
    @State private var failed = false
    let hash: String
    var fill = false

    var body: some View {
        Group {
            if let image {
                if fill {
                    Image(uiImage: image).resizable().scaledToFill()
                } else {
                    Image(uiImage: image).resizable().scaledToFit()
                }
            } else {
                Rectangle()
                    .fill(Color.hairline)
                    .aspectRatio(fill ? nil : 4 / 5, contentMode: .fit)
                    .overlay {
                        if failed { Image(systemName: "photo").foregroundStyle(Color.muted) }
                    }
            }
        }
        .task(id: hash) { await load() }
    }

    private func load() async {
        let data = await social.media(hash: hash)
        image = data.flatMap(UIImage.init(data:))
        failed = image == nil
    }
}
