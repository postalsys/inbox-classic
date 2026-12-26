# The screen of the headless Linux tests, sourced by linux-ui-e2e-run.sh and linux-deep-driver.sh: XVFB_SCREEN is the
# Xvfb arguments. Xvfb 26.1 gives its monitor 1280x1024 whatever the screen's size, and GTK keeps windows within the
# monitor, so there the monitor's size is given too (after -screen, or Xvfb does not start). Older ones have no -crtcs.
XVFB_SCREEN="-screen 0 1600x1100x24"
case "$(Xvfb -help 2>&1 || true)" in
*-crtcs*) XVFB_SCREEN="$XVFB_SCREEN -crtcs 1@1600x1100" ;;
esac
