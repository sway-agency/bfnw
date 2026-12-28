import SwiftUI

struct ProfileAvatar: View {
    let hash: String?
    let name: String
    let size: CGFloat

    var body: some View {
        Group {
            if let hash {
                RemoteImage(hash: hash, fill: true)
                    .frame(width: size, height: size)
                    .clipShape(Circle())
                    .overlay { Circle().stroke(Color.hairline, lineWidth: 0.5) }
            } else {
                Avatar(name: name, size: size)
            }
        }
        .accessibilityHidden(true)
    }
}
