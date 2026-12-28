import SwiftUI

enum Icon: String {
    case heart, heartFill = "heart.fill", comment, send, repost, close, more, arrowUp = "arrow.up"

    func image(size: CGFloat) -> some View {
        Image("icon.\(rawValue)")
            .resizable()
            .renderingMode(.template)
            .scaledToFit()
            .frame(width: size, height: size)
            .accessibilityHidden(true)
    }
}
