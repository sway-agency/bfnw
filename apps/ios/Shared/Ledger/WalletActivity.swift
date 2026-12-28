import Foundation
import Observation

@MainActor
@Observable
final class WalletActivity {
    private(set) var entries: [ActivityEntry] = []
    private(set) var rewardsTotal: UInt64 = 0
    private(set) var rewardedBlocks = 0
    private var settledIds: Set<String> = []
    let account: Data

    init(account: Data) {
        self.account = account
    }

    func ingest(_ block: AppliedBlock) {
        let date = Date(timeIntervalSince1970: TimeInterval(block.timestampMs) / 1000)
        for (index, credit) in block.credits.enumerated() where credit.account == account {
            settle(ActivityEntry(
                id: "credit-\(block.height)-\(index)", kind: .welcome, counterpart: nil,
                units: credit.units, status: .settled, height: block.height, date: date
            ))
        }
        let earned = block.rewards.filter { $0.account == account }.reduce(UInt64(0)) { $0 + $1.units }
        if earned > 0 { addReward(earned, height: block.height, date: date) }
        for transfer in block.transfers {
            guard let kind = kind(of: transfer) else { continue }
            settle(ActivityEntry(
                id: transfer.hash.hex, kind: kind,
                counterpart: kind == .sent ? transfer.recipient : transfer.sender,
                units: transfer.units, status: .settled, height: block.height, date: date
            ))
        }
    }

    func addPending(hash: String, recipient: Data, units: UInt64) {
        guard !settledIds.contains(hash) else { return }
        entries.insert(ActivityEntry(
            id: hash, kind: .sent, counterpart: recipient, units: units, status: .pending, height: nil, date: .now
        ), at: 0)
    }

    func entry(id: String) -> ActivityEntry? {
        entries.first { $0.id == id }
    }

    private func addReward(_ units: UInt64, height: UInt64, date: Date) {
        rewardsTotal += units
        rewardedBlocks += 1
        let id = "reward-\(date.formatted(.iso8601.year().month().day()))"
        if let index = entries.firstIndex(where: { $0.id == id }) {
            entries[index].units += units
            entries[index].height = height
            entries[index].date = date
            return
        }
        settle(ActivityEntry(
            id: id, kind: .reward, counterpart: nil, units: units, status: .settled, height: height, date: date
        ))
    }

    private func kind(of transfer: Transfer) -> ActivityEntry.Kind? {
        if transfer.sender == account { return .sent }
        if transfer.recipient == account { return .received }
        return nil
    }

    private func settle(_ entry: ActivityEntry) {
        guard settledIds.insert(entry.id).inserted else { return }
        entries.removeAll { $0.id == entry.id }
        let index = entries.firstIndex { $0.date < entry.date && $0.status != .pending } ?? entries.endIndex
        entries.insert(entry, at: index)
    }
}
