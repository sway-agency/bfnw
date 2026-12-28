import SwiftUI

struct SkeletonRows: View {
    var count = 3

    var body: some View {
        VStack(spacing: Spacing.m) {
            ForEach(0..<count, id: \.self) { _ in
                HStack(spacing: Spacing.m) {
                    Circle().frame(width: 40, height: 40)
                    VStack(alignment: .leading, spacing: Spacing.xs) {
                        Capsule().frame(width: 140, height: 12)
                        Capsule().frame(width: 80, height: 10)
                    }
                    Spacer()
                    Capsule().frame(width: 60, height: 12)
                }
            }
        }
        .foregroundStyle(Color.hairline)
        .accessibilityHidden(true)
    }
}
