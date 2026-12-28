import PhotosUI
import SwiftUI

struct VerifyView: View {
    @Environment(SocialService.self) private var social
    @State private var mode = VerifyMode.media
    @State private var pickerItem: PhotosPickerItem?
    @State private var text = ""
    @State private var link = ""
    @State private var file: VerifiedFile?
    @State private var verdict: Verdict?
    @State private var isChecking = false
    @State private var failed = false

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: Spacing.l) {
                    VerifyHero()
                    Picker("verify.mode", selection: $mode) {
                        ForEach(VerifyMode.allCases, id: \.self) { Text($0.label).tag($0) }
                    }
                    .pickerStyle(.segmented)
                    input
                    result
                }
                .padding(Spacing.m)
                .animation(Motion.springSnap, value: mode)
            }
            .scrollDismissesKeyboard(.interactively)
            .background(Color.canvas.ignoresSafeArea())
            .navigationTitle("verify.title")
            .navigationBarTitleDisplayMode(.inline)
            .socialDestinations()
        }
        .onChange(of: pickerItem) { _, item in Task { await load(item) } }
        .onChange(of: mode) { reset() }
        .sensoryFeedback(.success, trigger: verdict?.isKnown == true)
    }

    @ViewBuilder
    private var input: some View {
        switch mode {
        case .media: VerifyDropTile(pickerItem: $pickerItem, file: file)
        case .text: VerifyTextField(text: $text) { Task { await check(VerifiedFile.text(text)) } }
        case .link: VerifyLinkField(link: $link) { Task { await checkLink() } }
        }
    }

    @ViewBuilder
    private var result: some View {
        if isChecking {
            ProgressView("verify.checking").frame(maxWidth: .infinity).padding(Spacing.l)
        } else if failed {
            EmptyState(title: "verify.failed.title", message: "verify.failed.message")
        } else if let verdict {
            VerdictView(verdict: verdict).transition(.move(edge: .bottom).combined(with: .opacity))
        } else {
            VerifyExplainer()
        }
    }

    private func reset() {
        verdict = nil
        failed = false
        file = nil
    }

    private func load(_ item: PhotosPickerItem?) async {
        guard let item else { return }
        pickerItem = nil
        if let movie = try? await item.loadTransferable(type: MovieFile.self) {
            await check(await VerifiedFile.video(movie))
        } else if let data = try? await item.loadTransferable(type: Data.self) {
            await check(VerifiedFile.photo(data))
        }
    }

    private func check(_ file: VerifiedFile?) async {
        guard let file else { return }
        self.file = file
        await run { await social.verify(file.data, mime: file.mime) }
    }

    private func checkLink() async {
        guard let id = SwayLink.postId(in: link) else { return }
        await run {
            guard let provenance = await social.provenance(of: id) else { return nil }
            return Verdict(linked: provenance.post)
        }
    }

    private func run(_ lookup: () async -> Verdict?) async {
        isChecking = true
        verdict = nil
        let found = await lookup()
        withAnimation(Motion.springSnap) {
            verdict = found
            failed = found == nil
            isChecking = false
        }
    }
}
