import SwiftUI

struct OfflineBanner: View {
    let lastSync: Date?

    var body: some View {
        HStack(spacing: Spacing.s) {
            Image(systemName: "wifi.slash").accessibilityHidden(true)
            if let lastSync {
                Text("offline.since \(lastSync.formatted(date: .omitted, time: .shortened))")
            } else {
                Text("offline.never")
            }
        }
        .font(.caption)
        .foregroundStyle(Color.accent)
        .padding(.horizontal, Spacing.m)
        .padding(.vertical, Spacing.s)
        .background(Color.accentSoft, in: Capsule())
    }
}
