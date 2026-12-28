import AVFoundation
import SwiftUI

struct ReelViewer: View {
    @Environment(\.dismiss) private var dismiss
    @State private var current: String?
    let selection: ReelSelection

    var body: some View {
        NavigationStack {
            ScrollView(.vertical) {
                LazyVStack(spacing: 0) {
                    ForEach(selection.reels) { post in
                        ReelPage(post: post, isActive: current == post.id)
                            .containerRelativeFrame([.horizontal, .vertical])
                            .id(post.id)
                    }
                }
                .scrollTargetLayout()
            }
            .scrollTargetBehavior(.paging)
            .scrollPosition(id: $current)
            .scrollIndicators(.hidden)
            .ignoresSafeArea()
            .background(Color.black)
            .overlay(alignment: .topLeading) { closeButton }
            .toolbarVisibility(.hidden, for: .navigationBar)
            .socialDestinations()
        }
        .preferredColorScheme(.dark)
        .onAppear {
            current = selection.start
            try? AVAudioSession.sharedInstance().setCategory(.playback, mode: .moviePlayback)
        }
        .onDisappear { try? AVAudioSession.sharedInstance().setCategory(.ambient) }
    }

    private var closeButton: some View {
        Button { dismiss() } label: {
            Icon.close.image(size: 22)
                .foregroundStyle(.white)
                .frame(width: 40, height: 40)
                .glassEffect(.clear, in: Circle())
        }
        .padding(.leading, Spacing.m)
        .padding(.top, Spacing.s)
        .accessibilityLabel(Text("common.close"))
    }
}
