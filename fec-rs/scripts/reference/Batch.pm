# Test adapter only: no modal acknowledgement/delay, capture report text instead
# of drawing a PDF. Original faire_pdf() still computes and emits the verdict.
package Batch;
use strict;
use warnings;
use File::Basename qw(dirname);
use Cwd qw(abs_path);
BEGIN { *CORE::GLOBAL::sleep = sub { 0 }; }
sub flatten {
    my ($v) = @_;
    return ref($v) eq 'ARRAY' ? join(" | ", map { flatten($_) } @$v) : ($v // "");
}
sub capture {
    my ($text) = @_;
    open my $fh, '>>:encoding(UTF-8)', $ENV{REFERENCE_REPORT} or die $!;
    print $fh flatten($text), "\n";
    close $fh;
}
INIT {
    no warnings 'redefine';
    *main::Fenetre_KO = sub () { };
    $INC{dirname(abs_path($0)).'/alto2_pdf.pl'} = 1;
    *main::ombre = \&capture;
    *main::ajoute_paragraphe = \&capture;
    *main::ajoute_liste = \&capture;
    *main::ajoute_table = \&capture;
    *main::new_page = sub { };
    *main::sauve_pdf = sub { };
}
1;
