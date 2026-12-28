import Foundation
import Observation

@MainActor
@Observable
final class RunJournal {
    private static let storageKey = "journal.runs"
    private static let maxRuns = 200

    private(set) var runs: [BenchmarkRun] = RunJournal.load()

    func reload() {
        runs = Self.load()
    }

    func record(_ run: BenchmarkRun) {
        Self.append(run)
        reload()
    }

    static func append(_ run: BenchmarkRun) {
        let runs = Array(([run] + load()).prefix(maxRuns))
        guard let data = try? JSONEncoder().encode(runs) else { return }
        UserDefaults.standard.set(data, forKey: storageKey)
    }

    private static func load() -> [BenchmarkRun] {
        guard let data = UserDefaults.standard.data(forKey: storageKey) else { return [] }
        return (try? JSONDecoder().decode([BenchmarkRun].self, from: data)) ?? []
    }
}
