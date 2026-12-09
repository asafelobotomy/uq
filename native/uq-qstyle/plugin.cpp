// The Qt style plugin: QStyleFactory::create("uq"), QT_STYLE_OVERRIDE=uq, `-style uq`.
#include "uqstyle.h"

#include <QStylePlugin>

class UqStylePlugin : public QStylePlugin {
    Q_OBJECT
    Q_PLUGIN_METADATA(IID QStyleFactoryInterface_iid FILE "uqstyle.json")

public:
    QStyle *create(const QString &key) override
    {
        if (key.compare(QLatin1String("uq"), Qt::CaseInsensitive) != 0)
            return nullptr;
        return new uqstyle::Style;
    }
};

#include "plugin.moc"
