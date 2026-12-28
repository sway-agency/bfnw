import SwiftUI

struct ActivitySection: View {
    let entries: [ActivityEntry]
    let isReady: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.m) {
            Text("activity.title")
                .font(.headline)
                .foregroundStyle(Color.ink)
            if !isReady {
                SkeletonRows()
            } else if entries.isEmpty {
                EmptyState(title: "activity.empty.title", message: "activity.empty.message")
            } else {
                LazyVStack(spacing: 0) {
                    ForEach(entries) { entry in
                        NavigationLink(value: entry) {
                            ActivityRow(entry: entry)
                        }
                        .buttonStyle(.plain)
                    }
                }
                .background(Color.surface, in: RoundedRectangle(cornerRadius: Radius.card, style: .continuous))
            }
        }
    }
}
