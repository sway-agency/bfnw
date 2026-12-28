import SwiftUI

struct ProfileName: View {
    let name: String
    let isPrivate: Bool
    var font: Font = .headline

    var body: some View {
        HStack(spacing: Spacing.xs) {
            Text(name).font(font).foregroundStyle(Color.ink).lineLimit(1)
            if isPrivate {
                Image(systemName: "lock.fill")
                    .font(.micro)
                    .foregroundStyle(Color.muted)
                    .accessibilityLabel(Text("profile.private"))
            }
        }
    }
}
