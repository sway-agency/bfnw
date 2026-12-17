import Foundation
import Observation

@MainActor
@Observable
final class AppModel {
    static let initialUnits: UInt64 = 1_000
    static let transferUnits: UInt64 = 10

    let journal = RunJournal()
    private(set) var deviceKey: DeviceKey?
    private(set) var deviceAccount = Data()
    private(set) var balance: UInt64 = 0
    private(set) var recipientBalance: UInt64 = 0
    private(set) var isWorking = false
    private(set) var notice: LocalizedStringResource?
    private var ledger: DemoLedger?

    func start() {
        guard deviceKey == nil else { return }
        do {
            let key = try DeviceKey.loadOrCreate()
            let ledger = try DemoLedger(deviceKey: key.publicKey, initialUnits: Self.initialUnits)
            deviceKey = key
            deviceAccount = ledger.deviceAccount()
            self.ledger = ledger
            refreshBalances()
        } catch {
            notice = "error.key"
        }
    }

    func sendDemoTransfer() async {
        guard let deviceKey, let ledger else { return }
        isWorking = true
        defer { isWorking = false }
        do {
            let recipient = demoRecipient()
            let nonce = try ledger.nextNonce()
            let message = try ledger.transferSigningBytes(
                recipient: recipient, units: Self.transferUnits, nonce: nonce
            )
            let signature = try await Task.detached { try deviceKey.sign(message) }.value
            try ledger.applyTransfer(
                recipient: recipient, units: Self.transferUnits, nonce: nonce, signature: signature
            )
            refreshBalances()
            notice = "transfer.done"
        } catch is CoreError {
            notice = "error.transfer"
        } catch {
            notice = "transfer.cancelled"
        }
    }

    func runBenchmark() async {
        isWorking = true
        defer { isWorking = false }
        do {
            journal.record(try await Benchmark.run(trigger: .foreground))
            notice = nil
        } catch {
            notice = "error.benchmark"
        }
    }

    func scheduleBackgroundRun() {
        do {
            try BackgroundVerifier.schedule()
            notice = "benchmark.scheduled"
        } catch {
            notice = "error.schedule"
        }
    }

    private func refreshBalances() {
        guard let ledger else { return }
        balance = (try? ledger.balance(account: deviceAccount)) ?? 0
        recipientBalance = (try? ledger.balance(account: demoRecipient())) ?? 0
    }
}
