import SwiftUI

struct ReactionSummary: View {
    @Environment(SocialService.self) private var social
    @State private var showsLikers = false
    @State private var showsComments = false
    let post: FeedPost

    var body: some View {
        let likes = social.likeState(of: post).count
        let comments = social.commentCount(of: post)
        VStack(alignment: .leading, spacing: Spacing.xs) {
            if likes > 0 {
                Button { showsLikers = true } label: {
                    Text("post.likes \(likes)").font(.callout.weight(.bold)).foregroundStyle(Color.ink)
                }
                .buttonStyle(.plain)
                .disabled(!isMine)
            }
            if comments > 0 {
                Button { showsComments = true } label: {
                    Text("post.comments.all \(comments)").font(.callout).foregroundStyle(Color.subtle)
                }
                .buttonStyle(.plain)
            }
        }
        .sheet(isPresented: $showsLikers) { LikersSheet(post: post) }
        .sheet(isPresented: $showsComments) { CommentsSheet(post: post) }
    }

    private var isMine: Bool { post.author == social.myAccount }
}
