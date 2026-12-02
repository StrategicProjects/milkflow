# Homebrew formula for the `milkflow` command-line tool.
#
# This is the canonical copy. It is published by copying it into the tap
# repo `StrategicProjects/homebrew-tap` as `Formula/milkflow.rb`, after which
#   brew install strategicprojects/tap/milkflow
# works. It builds from source (needs Rust >= 1.85) on macOS and Linux.
#
# When cutting a release, update the tag in `url` and `sha256` (checksum of
# the GitHub auto-generated source tarball for that tag):
#   curl -sL https://github.com/StrategicProjects/milkflow/archive/refs/tags/vX.Y.Z.tar.gz | shasum -a 256
# Until the first tag exists only `brew install --HEAD` works.
class Milkflow < Formula
  desc "Simplified flow maps in the style of a metro map (SVG, HTML, TikZ)"
  homepage "https://strategicprojects.github.io/milkflow/"
  url "https://github.com/StrategicProjects/milkflow/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "0000000000000000000000000000000000000000000000000000000000000000"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/StrategicProjects/milkflow.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: "crates/milk-cli")
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/milkflow --version")

    # Three places, three flows: the corridor figure and its drawing contract.
    (testpath/"in.json").write <<~JSON
      {"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":4,"y":7},{"id":"c","x":-6,"y":-9}],
       "flows":[{"origin":"c","destination":"a","value":410},
                {"origin":"b","destination":"a","value":260},
                {"origin":"c","destination":"b","value":35}]}
    JSON
    system bin/"milkflow", "in.json", "--out", "out", "--name", "t"
    assert_match "<svg", (testpath/"out/t-corredores.svg").read
    assert_match "\"segments\"", (testpath/"out/t-spec.json").read
  end
end
