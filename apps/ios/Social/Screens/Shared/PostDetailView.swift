import SwiftUI

struct PostDetailView: View {
    @State private var provenance: FeedPost?
    @State private var toast: LocalizedStringResource?
    let post: FeedPost

    var body: some View {
        ScrollView {
            PostRow(post: post) { provenance = post } onReposted: { toast = $0 }
        }
        .background(Color.canvas.ignoresSafeArea())
        .navigationTitle("post.title")
        .navigationBarTitleDisplayMode(.inline)
        .sheet(item: $provenance) { ProvenanceSheet(post: $0) }
        .toast($toast)
    }
}
