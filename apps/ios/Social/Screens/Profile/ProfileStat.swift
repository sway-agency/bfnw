import SwiftUI

struct ProfileStat: View {
    let value: Int
    let label: LocalizedStringKey

    var body: some View {
        VStack(spacing: 0) {
            Text(value, format: .number)
                .font(.headline)
                .monospacedDigit()
                .contentTransition(.numericText())
            Text(label).font(.micro).foregroundStyle(Color.subtle)
        }
        .frame(maxWidth: .infinity)
        .accessibilityElement(children: .combine)
    }
}
