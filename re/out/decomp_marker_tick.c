=== FUN_14004ab60 14004ab60

int FUN_14004ab60(longlong param_1,undefined8 *param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong *plVar8;
  int iVar9;
  longlong *plVar10;
  longlong *plVar11;
  double dVar12;
  double dVar13;
  
  lVar4 = FUN_1402cebe8(*param_2,0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  if (lVar4 == 0) {
    lVar4 = 0;
    plVar7 = (longlong *)0x0;
  }
  else {
    if (param_2[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_2[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar7 = (longlong *)param_2[1];
  }
  if (lVar4 == 0) {
    lVar4 = FUN_1402cebe8(*param_2,0,&ChuniChartObject::RTTI_Type_Descriptor,
                          &ChuniChartEventBPMChange::RTTI_Type_Descriptor,0);
    if (lVar4 == 0) {
      lVar4 = 0;
      plVar6 = (longlong *)0x0;
    }
    else {
      if (param_2[1] != 0) {
        LOCK();
        piVar1 = (int *)(param_2[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plVar6 = (longlong *)param_2[1];
    }
    if (lVar4 == 0) {
      lVar4 = FUN_1402cebe8(*param_2,0,&ChuniChartObject::RTTI_Type_Descriptor,
                            &ChuniChartEventTimeline::RTTI_Type_Descriptor,0);
      if (lVar4 == 0) {
        lVar4 = 0;
        plVar10 = (longlong *)0x0;
      }
      else {
        if (param_2[1] != 0) {
          LOCK();
          piVar1 = (int *)(param_2[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plVar10 = (longlong *)param_2[1];
      }
      if (lVar4 == 0) {
        lVar4 = FUN_1402cebe8(*param_2,0,&ChuniChartObject::RTTI_Type_Descriptor,
                              &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor,0);
        if (lVar4 == 0) {
          lVar4 = 0;
          plVar11 = (longlong *)0x0;
        }
        else {
          if (param_2[1] != 0) {
            LOCK();
            piVar1 = (int *)(param_2[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          plVar11 = (longlong *)param_2[1];
        }
        if (lVar4 == 0) {
          lVar4 = FUN_1402cebe8(*param_2,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                &ChuniChartEventBeatChange::RTTI_Type_Descriptor,0);
          if (lVar4 == 0) {
            lVar4 = 0;
            plVar5 = (longlong *)0x0;
          }
          else {
            if (param_2[1] != 0) {
              LOCK();
              piVar1 = (int *)(param_2[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            plVar5 = (longlong *)param_2[1];
          }
          if (lVar4 == 0) {
            if (plVar5 != (longlong *)0x0) {
              LOCK();
              plVar8 = plVar5 + 1;
              lVar4 = *plVar8;
              *(int *)plVar8 = (int)*plVar8 + -1;
              UNLOCK();
              if ((int)lVar4 == 1) {
                (**(code **)*plVar5)(plVar5);
                LOCK();
                piVar1 = (int *)((longlong)plVar5 + 0xc);
                iVar9 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar9 == 1) {
                  (**(code **)(*plVar5 + 8))(plVar5);
                }
              }
            }
            if (plVar11 != (longlong *)0x0) {
              LOCK();
              plVar5 = plVar11 + 1;
              lVar4 = *plVar5;
              *(int *)plVar5 = (int)*plVar5 + -1;
              UNLOCK();
              if ((int)lVar4 == 1) {
                (**(code **)*plVar11)(plVar11);
                LOCK();
                piVar1 = (int *)((longlong)plVar11 + 0xc);
                iVar9 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar9 == 1) {
                  (**(code **)(*plVar11 + 8))(plVar11);
                }
              }
            }
            if (plVar10 != (longlong *)0x0) {
              LOCK();
              plVar11 = plVar10 + 1;
              lVar4 = *plVar11;
              *(int *)plVar11 = (int)*plVar11 + -1;
              UNLOCK();
              if ((int)lVar4 == 1) {
                (**(code **)*plVar10)(plVar10);
                LOCK();
                piVar1 = (int *)((longlong)plVar10 + 0xc);
                iVar9 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar9 == 1) {
                  (**(code **)(*plVar10 + 8))(plVar10);
                }
              }
            }
            if (plVar6 != (longlong *)0x0) {
              LOCK();
              plVar10 = plVar6 + 1;
              lVar4 = *plVar10;
              *(int *)plVar10 = (int)*plVar10 + -1;
              UNLOCK();
              if ((int)lVar4 == 1) {
                (**(code **)*plVar6)(plVar6);
                LOCK();
                piVar1 = (int *)((longlong)plVar6 + 0xc);
                iVar9 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar9 == 1) {
                  (**(code **)(*plVar6 + 8))(plVar6);
                }
              }
            }
            if (plVar7 != (longlong *)0x0) {
              LOCK();
              plVar6 = plVar7 + 1;
              lVar4 = *plVar6;
              *(int *)plVar6 = (int)*plVar6 + -1;
              UNLOCK();
              if ((int)lVar4 == 1) {
                (**(code **)*plVar7)(plVar7);
                LOCK();
                piVar1 = (int *)((longlong)plVar7 + 0xc);
                iVar9 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar9 == 1) {
                  (**(code **)(*plVar7 + 8))(plVar7);
                }
              }
            }
            return 0;
          }
          dVar13 = 0.0;
          iVar9 = 0;
          dVar12 = DAT_140398678;
          for (plVar8 = *(longlong **)(param_1 + 0x370); plVar8 != *(longlong **)(param_1 + 0x378);
              plVar8 = plVar8 + 2) {
            lVar3 = *plVar8;
            iVar2 = *(int *)(lVar3 + 0x20);
            if (*(int *)(lVar4 + 0x20) < iVar2) break;
            dVar13 = dVar13 + (double)((iVar2 - iVar9) * 0x780) * dVar12;
            dVar12 = (double)*(int *)(lVar3 + 0x24) / (double)*(int *)(lVar3 + 0x28);
            iVar9 = iVar2;
          }
          iVar9 = (int)((double)((*(int *)(lVar4 + 0x20) - iVar9) * 0x780) * dVar12 + dVar13);
          if (plVar5 != (longlong *)0x0) {
            LOCK();
            plVar8 = plVar5 + 1;
            lVar4 = *plVar8;
            *(int *)plVar8 = (int)*plVar8 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plVar5)(plVar5);
              LOCK();
              piVar1 = (int *)((longlong)plVar5 + 0xc);
              iVar2 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar2 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5);
              }
            }
          }
        }
        else {
          iVar9 = *(int *)(lVar4 + 0x20);
        }
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          plVar5 = plVar11 + 1;
          lVar4 = *plVar5;
          *(int *)plVar5 = (int)*plVar5 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
            (**(code **)*plVar11)(plVar11);
            LOCK();
            piVar1 = (int *)((longlong)plVar11 + 0xc);
            iVar2 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar2 == 1) {
              (**(code **)(*plVar11 + 8))(plVar11);
            }
          }
        }
      }
      else {
        iVar9 = *(int *)(lVar4 + 0x20);
      }
      if (plVar10 != (longlong *)0x0) {
        LOCK();
        plVar11 = plVar10 + 1;
        lVar4 = *plVar11;
        *(int *)plVar11 = (int)*plVar11 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar10)(plVar10);
          LOCK();
          piVar1 = (int *)((longlong)plVar10 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plVar10 + 8))(plVar10);
          }
        }
      }
    }
    else {
      iVar9 = *(int *)(lVar4 + 0x20);
    }
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar10 = plVar6 + 1;
      lVar4 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar6)(plVar6);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
  }
  else {
    iVar9 = *(int *)(lVar4 + 0x4c);
  }
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar6 = plVar7 + 1;
    lVar4 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return iVar9;
}


