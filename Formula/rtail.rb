class Rtail < Formula
  desc "Modern, high-performance log monitoring tool with advanced filtering"
  homepage "https://github.com/jlec/rtail"
  version "0.1.0"
  license "Apache-2.0"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/jlec/rtail/releases/download/v0.1.0/rtail-0.1.0-aarch64-apple-darwin.tar.gz"
      sha256 "PLACEHOLDER_ARM_SHA256" # aarch64
    else
      url "https://github.com/jlec/rtail/releases/download/v0.1.0/rtail-0.1.0-x86_64-apple-darwin.tar.gz"
      sha256 "PLACEHOLDER_INTEL_SHA256" # x86_64
    end
  end

  on_linux do
    url "https://github.com/jlec/rtail/releases/download/v0.1.0/rtail-0.1.0-x86_64-unknown-linux-musl.tar.gz"
    sha256 "PLACEHOLDER_LINUX_SHA256"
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
