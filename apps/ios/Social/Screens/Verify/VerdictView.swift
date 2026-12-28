import SwiftUI

struct VerdictView: View {
    let verdict: Verdict

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.m) {
            VerdictBanner(tone: tone, title: title, message: message)
            if !verdict.exact.isEmpty {
                Text("verify.section.exact").font(.headline)
                ForEach(verdict.exact) { VerdictMatch(post: $0, label: "verify.match.exact") }
            }
            if !verdict.similar.isEmpty {
                Text("verify.section.similar").font(.headline)
                ForEach(verdict.similar) { VerdictMatch(post: $0.post, label: "verify.match.similar") }
            }
            Text("provenance.disclaimer").font(.caption).foregroundStyle(Color.muted)
        }
    }

    private var tone: VerdictBanner.Tone {
        if !verdict.exact.isEmpty { return .found }
        return verdict.isKnown ? .partial : .unknown
    }

    private var title: LocalizedStringKey {
        if !verdict.exact.isEmpty { return "verify.exact.title" }
        if verdict.privateMatches > 0 { return "verify.private.title" }
        return verdict.similar.isEmpty ? "verify.unknown.title" : "verify.similar.title"
    }

    private var message: LocalizedStringKey {
        if !verdict.exact.isEmpty { return "verify.exact.message" }
        if verdict.privateMatches > 0 { return "verify.private.message" }
        return verdict.similar.isEmpty ? "verify.unknown.message" : "verify.similar.message"
    }
}
