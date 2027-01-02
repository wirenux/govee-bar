APPNAME  := Govee Bar
DMGNAME  := Govee-bar
ARM      := aarch64-apple-darwin
INTEL    := x86_64-apple-darwin

.PHONY: mac intel all clean

mac:
	$(call build,$(ARM),arm64)

intel:
	$(call build,$(INTEL),x86_64)

all: mac intel

clean:
	cargo clean
	rm -rf dist

define build
	cargo build --release --target $(1)
	cargo bundle --release --target $(1) --format osx
	$(eval APP := target/$(1)/release/bundle/osx/$(APPNAME).app)
	/usr/libexec/PlistBuddy -c "Add :NSLocalNetworkUsageDescription string Govee-bar needs local network access to control your Govee light" "$(APP)/Contents/Info.plist" 2>/dev/null || \
	/usr/libexec/PlistBuddy -c "Set :NSLocalNetworkUsageDescription Govee-bar needs local network access to control your Govee light" "$(APP)/Contents/Info.plist"
	codesign --force --deep -s - "$(APP)"
	mkdir -p dist
	rm -rf "dist/staging-$(2)"
	mkdir -p "dist/staging-$(2)"
	cp -R "$(APP)" "dist/staging-$(2)/"
	ln -s /Applications "dist/staging-$(2)/Applications"
	rm -f "dist/$(DMGNAME)-$(2).dmg"
	hdiutil create -volname "$(APPNAME)" -srcfolder "dist/staging-$(2)" -ov -format UDZO "dist/$(DMGNAME)-$(2).dmg"
	rm -rf "dist/staging-$(2)"
endef