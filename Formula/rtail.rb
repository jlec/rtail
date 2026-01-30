class Rtail < Formula
  desc "Modern, high-performance log monitoring tool with advanced filtering"
  homepage "https://github.com/jlec/rtail"
  version "0.1.0"
  license "Apache-2.0"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/jlec/rtail/releases/download/v0.1.0/rtail-0.1.0-aarch64-apple-darwin.tar.gz"
      sha256 "42288abb59e542d9ec7d80aa7ccd3203afa5cef1344663bf540d899a08aab542" # aarch64
    else
      url "https://github.com/jlec/rtail/releases/download/v0.1.0/rtail-0.1.0-x86_64-apple-darwin.tar.gz"
      sha256 "83b428fa23cc84090107567f2d9544d8623a21036f9725411f5101a5ccd01007" # x86_64
    end
  end

  on_linux do
    url "https://github.com/jlec/rtail/releases/download/v0.1.0/rtail-0.1.0-x86_64-unknown-linux-musl.tar.gz"
    sha256 "e47f4a75034ca3b905a7faf5311786a111c64783e144ac7eeefe47ce9f3858bd"
  end

  def install
    bin.install "rtail"
  end

  test do
    # Test that the binary exists and runs
    assert_match version.to_s, shell_output("#{bin}/rtail --version")

    # Test basic functionality with a test file
    (testpath/"test.log").write("test log entry\n")
    output = shell_output("timeout 1 #{bin}/rtail #{testpath}/test.log 2>&1 || true")
    assert_match "test log entry", output
  end
end
