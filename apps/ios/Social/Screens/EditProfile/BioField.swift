import SwiftUI

struct BioField: View {
    private static let maxCharacters = 150

    @Binding var bio: String

    var body: some View {
        VStack(alignment: .trailing, spacing: Spacing.xs) {
            TextField("profile.edit.bio.placeholder", text: $bio, axis: .vertical)
                .lineLimit(3...6)
            Text("\(bio.count)/\(Self.maxCharacters)")
                .font(.micro.monospacedDigit())
                .foregroundStyle(bio.count > Self.maxCharacters ? Color.accent : Color.muted)
        }
    }
}
