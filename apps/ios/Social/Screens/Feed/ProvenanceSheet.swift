import SwiftUI

struct ProvenanceSheet: View {
    @Environment(SocialService.self) private var social
    @Environment(\.dismiss) private var dismiss
    @State private var provenance: Provenance?
    @State private var failed = false
    let post: FeedPost

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: Spacing.l) {
                    ProvenanceSummary(post: provenance?.post ?? post)
                    if let provenance {
                        ProvenanceTimeline(title: "provenance.lineage", posts: provenance.lineage)
                        ProvenanceTimeline(title: "provenance.reposts", posts: provenance.reposts)
                    } else if failed {
                        EmptyState(title: "provenance.failed.title", message: "provenance.failed.message")
                    } else {
                        SkeletonRows(count: 2)
                    }
                }
                .padding(Spacing.m)
            }
            .background(Color.canvas.ignoresSafeArea())
            .navigationTitle("provenance.title")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("common.close") { dismiss() }
                }
            }
        }
        .task {
            provenance = await social.provenance(of: post.id)
            failed = provenance == nil
        }
    }
}
