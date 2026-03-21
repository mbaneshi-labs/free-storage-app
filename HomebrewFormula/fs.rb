class Fs < Formula
  desc "Unified file, directory, and system operations tool"
  homepage "https://github.com/mbaneshi-labs/free-storage-app"
  url "https://github.com/mbaneshi-labs/free-storage-app/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "cdd1d75fa39d541626fa43a6d793bb3d8731539be398958b98d54f5ee976b892"
  license "MIT"
  version "0.1.0"

  depends_on "rust" => :build
  depends_on "node" => :build # for frontend

  def install
    # Build frontend
    cd "frontend" do
      system "npm", "ci"
      system "npm", "run", "build"
    end

    # Build Rust binary
    system "cargo", "build", "--release", "-p", "fs-tool"
    bin.install "target/release/fs"

    # Generate shell completions
    output = Utils.safe_popen_read(bin/"fs", "completions", "bash")
    (bash_completion/"fs").write output
    output = Utils.safe_popen_read(bin/"fs", "completions", "zsh")
    (zsh_completion/"_fs").write output
    output = Utils.safe_popen_read(bin/"fs", "completions", "fish")
    (fish_completion/"fs.fish").write output
  end

  test do
    assert_match "fs", shell_output("#{bin}/fs --version")
  end
end
