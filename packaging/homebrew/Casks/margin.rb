cask "margin" do
  version "0.12.1"
  sha256 "1db0135fd608d8238a5693fdb9ecdc1d48b22f006227a745688b2c47ba0d1448"

  url "https://github.com/Abulkosim/margin/releases/download/v#{version}/Margin_#{version}_universal.dmg"
  name "Margin"
  desc "Menu bar usage limits for Claude and Codex accounts"
  homepage "https://abulkosim.github.io/margin/"

  livecheck do
    url :url
    strategy :github_latest
  end

  auto_updates true
  depends_on macos: :monterey

  app "Margin.app"

  zap trash: [
    "~/Library/Application Support/com.abulkosim.margin",
    "~/Library/LaunchAgents/Margin.plist",
  ]

  caveats <<~EOS
    Margin is not notarized, so macOS blocks the first launch.
    Open System Settings → Privacy & Security, click Open Anyway, then Open.
    On macOS 12–14, Control-click Margin in Applications → Open also works.
  EOS
end
